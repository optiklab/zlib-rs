# Verified twin: theorem and induction plan

## Status and intended theorem

Baseline: upstream commit `5dbef50`, initially clean worktree. This is a
same-source verification effort, not a second executable implementation.
The eventual whole-library theorem below is a **target, not an established
result**. See `..\verus\README.md` for the currently checked boundary.

The agreed shorter deliverable is now consolidated in
**[verification-scoped-theorem.md](verification-scoped-theorem.md)**:
conditional x86 final-stored zlib members (payload0..65535), arbitrary rejected
two-byte headers, and an optional Bad-state retry through physical State
recovery and contracted release. This is a reviewable scoped result, not a
replacement for the whole-library target or independent approval.

Bad-state retry qualification now passes unrestricted roots and exact replays:
2690/0 x64,2874/0 x86. Reconciliation accepts511 inputs,4/28 controls (sixteen
equivalent/negative pairs),16352 control-input hashes and six native/quality
records. Four commands each pass thirteen related zlib tests on both widths
and debug/release; format and Clippy pass. The native branch uses the checked
bad helper. A retry replaces the original error with "repeated call with bad
state", with zero new progress and unchanged counters/checksum.
Repository receipt: `..\verus\experiments\scoped-zlib-review\qualification.json`;
full evidence: `files\zlib-error-retry-qualification-v2`.
The initial x86 root failed2873/1 on control_prefix_header's solver budget.
An isolated prover context fixes it without changing its body, contract or
rlimit40; the failed evidence remains preserved. This is a focused-delta
qualification, not a cumulative control sweep or the full native matrix.
The source is checkpoint931b9c0 plus that proof-only attribute.

Preceding focused-delta error-path integration covers arbitrary two-byte zlib headers
rejected by the RFC1950 header model (configured window15, zlib-only wrapper),
with an arbitrary input suffix and supplied output capacity including zero.
The checked composition constructs and resets a physical State, rejects the
header, recovers canonical I/O/Window and raw State storage, and uses the
State's allocation fields for matching contracted release; allocation failure
preserves I/O. Header group focus21/0, physical recovery3/0 and allocator1/0
pass; strengthened BitReader fill/need provenance contracts focus5/0 on both
widths. Unrestricted roots/exact replays pass2690/0 x64 and2871/0 x86.
Live-source reconciliation accepts511 inputs,4/18 controls (eleven
equivalent/negative pairs),11242 control-input hashes and six guarded
native/quality records. Four native commands each pass twelve related zlib
tests across both widths/debug-release; the exhaustive rejection test covers
every invalid two-byte header with zero/nonzero output capacity. Receipt:
`files\zlib-header-rejection-development-v2\header-rejection-focused-delta-audit.json`.
This is not a cumulative control sweep or a rerun of the full native matrix.
The prior State-metadata receipt and exact five-input delta are pinned.
An existing frame proof needed solver-context isolation, not a higher rlimit
or weakened contract. The later scoped qualification above adds one Bad-state
retry; general repeated-call induction and other decoder modes remain separate.

The actual C-header acquisition/clearing obligation has a separately reproduced
frontend blocker: structurally exposing the actual `z_stream` fails on its
function-pointer fields even without callback invocation. See
`verus-upstream-fixes.md`; no new axiom or ABI change is used to bypass it.

Preceding focused-delta integration additionally initializes State's allocation_start
and total_allocation_size, preserves them through physical-slot execution, and
uses the recovered completed-State fields for arena reclamation and release.
Roots/exact replays pass2690/0 x64 and2859/0 x86. Reconciliation against the live
source accepts511 inputs,10/16 controls (thirteen equivalent/negative pairs),
13286 hashes and34 native records/thirty-two nonempty commands. Receipt:
`files\zlib-state-metadata-development-v2\zlib-state-metadata-focused-delta-audit.json`.
Native allocation-field stability passes on both widths. The preceding full
audit and four-input delta are pinned; the inherited cumulative x86 sweep is
still deferred. No new trust or rlimit increase is used. Public C-header
acquisition/clearing, actual callback binding, other profiles/platforms and
independent approval remain open.

Preceding focused-delta integration joins conditional allocation to a physical
typed State slot. Reset and header/payload/trailer scheduling run through a
mutable reference borrowed from that slot. State/Writer retirement recovers
canonical input/output/Window permissions and raw State bytes; the complete
arena returns to the matching release contract. Roots/exact replays pass2690/0
x64 and2859/0 x86. Reconciliation accepts511 inputs,10/12 controls (eleven
equivalent/negative pairs),11242 hashes and34 native records/thirty-two nonempty
commands. Receipt:
`files\zlib-state-slot-development-v2\zlib-state-slot-focused-delta-audit.json`.
This is explicitly not a rerun of the inherited cumulative x86 control sweep.
The preceding full-control audit and exact four-input source delta are pinned.
No new trust or rlimit increase is used.

The metadata strengthening first focused4/0 for the State-slot module and1/0
for allocator composition. Two equivalent/negative pairs separately checked
the recorded extent and returned base before unrestricted integration.

The preceding stack-local backing composition passes2690/0 x64 and2855/0 x86
roots/exact replays. Its unfinished cumulative x86 control run was stopped and
preserved when the physical-slot composition superseded it; it has no full audit.
The inherited cumulative x86 sweep is deferred, not silently counted as rerun.
The last complete cumulative-control milestone remains the empty-member audit.

Preceding full-control audit removes the nonempty-payload restriction from constructed
header scheduling, single-output recovery and general lender teardown. Empty
stored headers advance through zero-length CopyBlock to Check, checksum1 and
data_type64 before fragmented trailer processing. Nonempty guarantees remain
unchanged. Header-transition focus passes10/0 and constructor/schedule/recovery
focus13/0; both-width native empty-message regressions, format and Clippy pass.
Roots/exact replays pass2690/0 x64 and2854/0 x86; reconciliation accepts510
inputs,10/100 controls (fifty-five equivalent/negative pairs),56100 hashes
and34 native records/thirty-two nonempty test commands. Receipt:
`files\zlib-empty-member-development\zlib-empty-member-use-case-audit.json`.
Counts remain unchanged while the quantified payload domain expands to0..65535.

Preceding scoped audit: general finite header/payload scheduling composes
complete State/Writer teardown (focus1/0). Every used and unused supplied
output lender resolves with exact pointer/contents/suffix; the Window lender
returns fully initialized with zero padding. Only metadata and ghost historical
output snapshots remain, not live permissions. Their execution-order payload
concatenation is exact. This closes a general supplied-loan release obligation,
not acquisition of arbitrary canonical owner collections from C. Three native
header tests pass on both widths, including independent output collections,
early completion and untouched unused buffers. Unrestricted roots/exact replays
pass2690/0 x64 and2854/0 x86; reconciliation accepts510 inputs,10/96 controls
(fifty-three equivalent/negative pairs),54060 hashes and34 guarded native
records/thirty-two nonempty test commands. Receipt:
`files\zlib-header-release-development\zlib-header-release-use-case-audit.json`.

Preceding scoped audit: a two-output extension focuses1/0. After the same
finite header construction, an insufficient first output receives an arbitrary
input offer; a whole-payload-capacity fallback completes the member. All four
canonical input/first-output/last-output/Window permissions return, with exact
payload portions at the observed split and untouched suffixes. The composition
exports the observed split bounded by first capacity, not its min(input,capacity)
formula. Both-width two-buffer native tests, format and Clippy pass.
Unrestricted roots/exact replays pass2690/0 x64 and2853/0 x86; reconciliation
accepts510 inputs,10/90 controls (fifty equivalents/fifty semantic rejections),
51000 control-input hashes and34 guarded native records/thirty-two nonempty
test commands. Receipt:
`files\zlib-header-outputs-development\zlib-header-outputs-use-case-audit.json`.
Raw public acquisition, heap-State/callback binding, arbitrary output-owner
collections, remaining profiles/platforms and independent approval stay open.

Preceding scoped audit: a bounded x86 client recovers
the supplied input, output and fully initialized Window capabilities after
finite phase-bounded headers and one sufficient payload/trailer call. Writer
vector retirement focuses2/0, empty header resources2/0 and owner recovery1/0.
The separate Window initialized_storage_frame lemma exports full initialization
and verifies1/0 on both widths. Adding that quantified fact to history_frame
instead caused an existing x86 schedule loop to exceed rlimit40 in the first
unrestricted root (2850 verified,1 error). Isolating the new fact preserves
the accepted history_frame contract; the affected schedule again focuses2/0.
Fresh v2 unrestricted roots and exact replays pass2690/0 x64 and2852/0 x86.
Reconciliation accepts510 inputs,10/84 controls (forty-seven equivalents and
forty-seven semantic rejections),47940 control-input hashes and34 guarded native
records/thirty-two nonempty test commands. Receipt: session
`files\zlib-header-recovery-development-v2\zlib-header-recovery-use-case-audit.json`.
Native post-end input/output preservation passes. This completes borrowed
resource recovery for this bounded client, not actual C allocator/free binding
or arbitrary physical output-owner collections.

Preceding scoped audit: constructed x86 **phase-bounded header through
payload/trailer scheduling** qualifies unrestricted roots and exact replays at
2689/0 x64 and2846/0 x86,510 inputs,10/76 controls (forty-three equivalents and
forty-three semantic rejections),43860 control-input hashes and34 guarded native
records/thirty-two nonempty test commands. Receipt: session
`files\zlib-header-schedule-development\zlib-header-schedule-use-case-audit.json`.
Typed stored-header resupply, a finite header schedule,
and State/Window construction now connect to the payload/trailer schedule.
Header offers stop at the two-byte RFC1950 boundary and seven-byte stored-header
end; two sufficient header fallbacks and a sufficient final payload fallback
guarantee completion for a nonempty final stored block. Physical loans/Writers
remain supplied. Both-width/profile guarded native matrices and complete
mutation-control reconciliation pass. Full resource teardown, raw public
ABI/allocator acquisition, other profiles/platforms and independent assurance
remain open; the whole-library target is not established.

Preceding scoped continuation: **empty exits and two-byte zlib header resupply**
qualifies2689/0 x64 and2836/0 x86 roots/exact pins,510 inputs,10/66 controls
(thirty-eight equivalents/thirty-eight semantic rejections),38760 control-input
hashes and34 guarded native records/thirty-two nonempty test commands. Receipt:
session `files\zlib-header-development\zlib-header-use-case-audit.json`.
The same-source empty-output settlement preserves CRC state, counters/cursors,
checksum, Writer and Window resources; public inflate uses it only for the
x86 non-Adler empty-output exit. X64 SIMD behavior is unchanged.
The typed x86 two-byte RFC1950 transition covers zero input, cached one-byte
prefixes and completion into TypeDo with exact exit metadata. It does not yet
prove a finite header schedule or header-to-payload composition. The next join
is the stored block tag and fragmented LEN/NLEN header, followed by composition
with the qualified payload/trailer schedule. Raw ABI/allocator acquisition,
complete teardown/message publication, other profiles, CRC/SIMD and independent
approval remain open. No trust, accepted contract or rlimit was relaxed.

Preceding scoped continuation: **constructed x86 payload/trailer I/O schedules**
qualifies2688/0 x64 and2830/0 x86 roots/exact pins,510 inputs,8/60 controls
(thirty-four equivalents/thirty-four semantic rejections),34680 control-input
hashes and30 guarded native records/twenty-eight nonempty test commands. Receipt:
session `files\zlib-constructed-streaming-development\zlib-constructed-streaming-use-case-audit.json`.
Actual State/Window construction, initialization, reset and first header/prefix
decoding establish the cross-phase invariant without a supplied-ready-State
premise. Finite prefix input/output offers cross payload/trailer boundaries;
a sufficient final fallback guarantees completion. Completed State and all
retired/unused Writers preserve exact whole payload, checksum/public metadata,
output suffixes, offered input tail and Window padding/release authority.
Physical input/Window loans and valid empty Writers remain supplied resources.
Header fragmentation, raw ABI/allocator acquisition, complete teardown,
message publication, other profiles, CRC/SIMD and independent approval stay open.

Preceding scoped continuation: **x86 payload/trailer I/O schedules**
qualifies2688/0 x64 and2827/0 x86 roots/exact pins,510 inputs,8/58 controls
(thirty-three equivalents/thirty-three semantic rejections),33660 control-input
hashes and30 guarded native records/twenty-eight nonempty test commands. Receipt:
session `files\zlib-streaming-development\zlib-streaming-use-case-audit.json`.
From supplied CopyBlock or Check State with a live initialized Window, arbitrary
finite prefix offers may now finish payload and accept/resupply0..3 trailer
bytes. Zero input/output, exact incremental checksum/counters, terminal
success/error, unused Writers and every retained output suffix are covered.
The final fallback supplies complete remaining input and sufficient output;
termination decreases schedule length. The previous leave-one-byte restriction
is removed. Early completion exposes exactly the offered trailing-input prefix.
This schedule still receives an established State and physical resources.
Header fragmentation, public dispatcher/ABI/allocator acquisition, complete
teardown, message publication, other profiles, CRC/SIMD and independent approval
remain open.

Preceding scoped continuation: **x86 payload input/output prefix schedules**
qualifies2688/0 x64 and2815/0 x86 roots/exact pins,510 inputs,8/50 controls
(twenty-nine equivalents/twenty-nine semantic rejections),29580 control-input
hashes and26 guarded native records/twenty-four nonempty test commands. Receipt:
session `files\zlib-io-prefixes-development\zlib-io-prefixes-use-case-audit.json`.
From established CopyBlock State, the partial step handles zero or insufficient
input/output with exact min(input, output) copying, incremental Adler/history,
bytes/cursors/totals and preserved storage. The finite prefix schedule clips
input offers to leave one payload byte, then supplies all remaining input and
sufficient final output; exact completion and all prior Writer suffixes are
proved. This deliberate schedule restriction is not arbitrary streaming.
The constructed finite-output cases remain included. Header fragmentation,
public dispatcher/ABI/allocator acquisition, complete teardown, message
publication, other profiles, CRC/SIMD and independent approval remain open.

Preceding scoped continuation: **constructed x86 finite output schedules**
qualifies2688/0 x64 and2809/0 x86 roots/exact pins,510 inputs,8/44 controls
(twenty-six equivalents/twenty-six semantic rejections),26520 control-input
hashes and22 guarded native records/twenty nonempty test commands. Receipt:
session `files\zlib-constructed-schedule-development\zlib-constructed-schedule-use-case-audit.json`.
Actual State/Window construction, initialization, reset and header/prefix
decoding establish the finite schedule invariant without a ready-State
premise. Explicit input/Window loans and valid empty Writers remain required.
The completed State retains its final Writer/Window; all retired/unused
Writers return with exact whole payload, trailer outcome and public metadata.
Final output suffixes, initialized Window padding and borrowed Window release
authority survive. This is not raw API/allocator acquisition, complete
resource teardown, arbitrary input fragmentation, message publication,
other profiles, CRC/SIMD or independent approval.

Preceding scoped continuation: **finite x86 typed-stream output schedules**
qualifies2688/0 x64 and2806/0 x86 roots/exact pins,510 inputs,8/42 controls
(twenty-five equivalents/twenty-five semantic rejections),25500 control-input
hashes and22 guarded native records/twenty nonempty test commands. Receipt:
session `files\zlib-schedule-development\zlib-schedule-use-case-audit.json`.
From an established CopyBlock State and supplied Writer resources, any finite
sufficient-capacity output list completes the remaining stored member,
including intermediate zero-capacity offers. Induction proves termination,
exact incremental checksum/bytes/totals and terminal success/error metadata.
Every retired/unused Writer is returned; final output suffixes and Window
storage/padding/ownership are preserved. The constructed two-call case remains
included, but this schedule theorem does not acquire its initial State through
the public API or cover arbitrary input fragmentation. Raw message publication,
enclosing dispatcher/ABI acquisition, other profiles, CRC/SIMD and independent
approval remain open.

Preceding scoped continuation: **constructed x86 output exhaustion/resupply**
qualifies2688/0 x64 and2800/0 x86 roots/exact pins,510 inputs,8/36 controls
(twenty-two equivalents/twenty-two semantic rejections),22440 control-input
hashes and22 guarded native records/twenty nonempty test commands. Receipt:
session `files\zlib-output-development\zlib-output-use-case-audit.json`.
Two Finish calls now compose actual typed stream fields with insufficient
first output, including zero capacity, followed by distinct sufficient output.
For stored payloads1..65535, arbitrary checksum/tail and every first capacity
below payload length, exact prefix Adler/history, remaining payload, final
bytes/status/accounting and no duplicate settlement are proved. Construction
and teardown recover one input, two output and one initialized Window
permission, preserving output suffixes and Window padding. Input resupply
explicitly reconstructs the pointer from the supplied physical owner.
This closes this supplied-resource two-call case, not arbitrary streaming,
raw message publication, enclosing dispatcher/ABI acquisition, other profiles,
CRC/SIMD or independent approval.

Preceding scoped continuation: **constructed x86 typed-stream zlib member**
qualifies2687/0 x64 and2784/0 x86 roots/exact pins,510 inputs,6/28 controls
(seventeen equivalents/seventeen semantic rejections),17340 control-input
hashes and18 guarded native records/sixteen nonempty test commands. Receipt:
session `files\zlib-typed-development\zlib-typed-use-case-audit.json`.
Actual State construction and a typed stream view now compose entry checking,
header/payload/trailer decoding, Adler settlement and data_type/return
publication for stored payloads0..65535 and arbitrary checksum/tail.
Both physical input/output permissions are recovered with exact bytes,
checksum, metadata and preserved suffixes. The allocator is a supplied opaque
value; no callback is invoked or assumed. State error text is proved, but the
raw stream message pointer is framed rather than published. Raw C-string
publication, enclosing public dispatch/ABI acquisition, arbitrary schedules,
other profiles, CRC/SIMD and independent approval remain open.

Preceding scoped continuation: **actual decoder stream field binding**
qualifies2686/0 x64 and2776/0 x86 roots/exact pins,510 inputs,4/22 controls
(thirteen equivalents/thirteen semantic rejections),13260 control-input hashes
and18 guarded native records/sixteen nonempty test commands. Receipt: session
`files\inflate-stream-development\inflate-stream-use-case-audit.json`.
The actual `InflateStreamView` preserves the public coupled-lifetime alias and
C layout. Public `inflate` now calls checked methods for pointer-entry policy
on both widths and Adler exit settlement on x86. Exact counters, cursors,
availability and checksum publication bind to actual stream fields rather than
independently supplied metadata loans; unrelated fields, the State loan and
Window history/padding/ownership are framed. Non-null checks do not establish
allocation validity. Raw C-header/allocator acquisition, complete dispatcher
induction, general schedules, SIMD/CRC and independent approval remain open.

Preceding scoped continuation: **constructed x86 two-call zlib stored member**
qualifies2685/0 x64 and2774/0 x86 roots/exact pins,509 inputs,2/18 controls
(ten equivalents/ten semantic rejections),10180 control-input hashes and
18 guarded native records/sixteen nonempty test commands. Receipt: session
`files\zlib-split-development\zlib-split-use-case-audit.json`.
Actual State and initialized32832-byte Window construction now compose two
Finish calls split after any0..3 trailer bytes. The first call proves
BufError/Check, computed Adler, retained checksum bytes and exact output;
resupply proves exact success/checksum-error completion without counting the
payload twice. Both input permissions, both output permissions and the Window
permission are recovered; the second output is unchanged and initialized
Window padding is preserved. The bounded payload range remains0..65535.
This models explicit physical buffers and native-used helpers, not acquisition
through the public dispatcher/C ABI or arbitrary streaming schedules.

Preceding scoped continuation: **constructed x86 zlib stored-member ownership**
qualifies2685/0 x64 and2760/0 x86 roots/exact pins,509 inputs,2/12 controls
(seven equivalents/seven semantic rejections),7126 control-input hashes and
18 guarded native records/sixteen nonempty test commands. Receipt: session
`files\zlib-constructed-development\zlib-constructed-use-case-audit.json`.
The actual State constructor, reset configuration/fields and input installation
establish readiness from physical input/output permissions; no ready State or
Writer is supplied. Every final stored payload of length0..65535, arbitrary
checksum and trailing input has the exact previously checked bytes, return
code and metadata. Both permissions are recovered, including the initialized
decoded prefix and unchanged output suffix. The native regression now checks
this constructor/helper path as well as the public inflater. Public dispatcher
and C ABI/header/allocator acquisition, general streaming and independent
approval remain open.

Preceding scoped continuation: **complete bounded x86 zlib stored member**
qualifies2685/0 x64 and2758/0 x86 roots/exact pins,509 inputs,2/10 controls
(six equivalents/six semantic rejections),6108 control-input hashes and
18 guarded native records/sixteen nonempty test commands. Receipt: session
`files\zlib-stored-development\zlib-stored-use-case-audit.json`.
From supplied State and physical I/O resources, actual native-used helpers
compose the RFC1950 header, every final stored payload of length0..65535,
arbitrary32-bit checksum trailer and public exit. Exact StreamEnd/Done versus
DataError/Bad/message, RFC Adler, decoded bytes, counters, cursors, availability,
data_type, arbitrary unconsumed input tail and untouched output suffix are
proved. Reader pointer-advance contracts are strengthened, not assumed.
State construction, enclosing public dispatch/cross-call induction and C ABI
loan acquisition remain separate; this is not whole-library verification.

Preceding scoped continuation: **actual x86 public Adler exit accounting**
qualifies2685/0 x64 and2745/0 x86 roots/exact pins,509 inputs,2/8 controls
(five equivalents/five semantic rejections),5090 control-input hashes and
14 guarded native records/twelve nonempty test commands. Receipt: session
`files\adler-exit-development\adler-exit-use-case-audit.json`.
Native-used `State::settle_adler_output` composes checkpoint-aware settlement,
wrapping counters, exact input/output cursors and availability with
initialized-prefix history/checksum updates and public checksum publication.
Reader/Writer ownership and unrelated State are unchanged; Window geometry,
history, cursors, padding and ownership are framed. Supplied metadata field
loans and dispatch-exit resource invariants remain explicit premises, not
proofs of C-header acquisition or general public scheduling.

Preceding scoped continuation: **actual x86 history-to-public-checksum binding**
qualifies2685/0 x64 and2744/0 x86 roots/exact pins,509 inputs,2/8 controls
(five equivalents/five semantic rejections),5090 control-input hashes and
14 guarded native records/twelve nonempty test commands. Receipt: session
`files\adler-publication-development\adler-publication-use-case-audit.json`.
The native-used State helper joins the initialized written prefix, Window
update policy, validation flag, history/cursors/padding/ownership and publication
through a supplied mutable checksum-field loan. Publication equals the final
State checksum, not its pre-update value. The no-checksum owner/State cursor
frame is checked on both widths. C-header/loan acquisition, CRC/SIMD dispatch,
whole-stream induction and independent model approval remain open.

Preceding scoped continuation: **actual x86 zlib terminal State transition**
qualifies2685/0 x64 and2743/0 x86 roots/exact pins,509 inputs,2/12 controls
(seven equivalents/seven semantic rejections),7126 control-input hashes and
14 guarded native records/twelve nonempty test commands. Receipt: session
`files\zlib-terminal-development\zlib-terminal-use-case-audit.json`.
Owned trailer input, partial retention, computed Adler comparison, accounting
and exact Ok/Check, DataError/Bad/message and StreamEnd/Done outcomes are
joined without a supplied-ready-word premise. x64 retains native compatibility,
not a proof of its SIMD checksum path. Whole-stream/cross-call induction and
public API acquisition/publication remain outside this State boundary.

Preceding scoped continuation: **actual State zlib wrapper adapters** qualifies
2685/0 x64 and2740/0 x86 roots/exact pins,509 inputs,8/18 controls
(thirteen equivalents/thirteen semantic rejections),13234 control-input
hashes and14 guarded native records/twelve nonempty test commands. Receipt:
session `files\state-wrapper-v2\state-wrapper-use-case-audit.json`.
Header, dictionary-ID and dictionary-resume State wiring is checked on both
widths. On x86, the written-prefix history/checksum and buffered Adler trailer
step additionally prove exact accounting, validation and reader frames.
An initial x86 rlimit40 failure was resolved by isolating checksum/history
proof blocks, without new trust, weaker contracts or a larger resource budget.
The terminal continuation joins actual trailer input acquisition to validation;
the lower buffered-trailer helper retains its at-least32-bit precondition. Public scheduling,
cross-call induction and ABI ownership remain open.

Preceding scoped continuation: **actual x86 output and Window Adler composition**
qualifies2682/0 x64 and2735/0 x86 roots/exact pins,509 inputs, two/sixteen
controls (nine equivalents/nine semantic rejections),9162 control-input hashes
and22 guarded native records/twenty nonempty test commands. Receipt: session
`files\output-adler-development\output-adler-use-case-audit.json`.
On x86, native-used code now joins checksum calculation to the initialized
Writer prefix and physical Window history, preserves output suffixes and
Window padding/ownership, and checksums all appended input including evicted
prefix bytes. Scalar concatenation, including empty/noncanonical seeds, is
also checked on x64. CRC compatibility is tested, not proved by this tranche.
The State-wrapper continuation binds Window/checksum updates to enclosing State and
written-prefix accounting. General wrapper scheduling and ABI ownership remain open.

Preceding scoped continuation: **actual decoder State dictionary installation**
qualifies2681/0 x64 and2730/0 x86 roots/exact pins,509 inputs, six/ten controls
(eight equivalents/eight semantic rejections),8144 control-input hashes and
ten guarded native records/eight nonempty test commands. Receipt: session
`files\decoder-state-dictionary-development\state-dictionary-use-case-audit.json`.
Both widths prove supplied-identifier installation and complete unrelated-State
frames. On **x86**, the actual public Rust Adler dispatcher and native-used
State checksum calculation are also checked: the identifier is computed from
the dictionary bytes, not supplied as a theorem premise. Native dispatch
branches were moved unchanged; x86 has no SIMD branch. SIMD dispatch,
public stream/ABI acquisition and whole-wrapper scheduling remain open.

Preceding scoped continuation: **actual decoder State reset/configuration**
qualifies2680/0 x64 and2727/0 x86 roots/exact pins,508 inputs, six controls per
width (four equivalents/eight semantic rejections total),6096 control-input
hashes and14 guarded native records/twelve nonempty test commands. Receipt:
session `files\decoder-state-reset-development\state-reset-use-case-audit.json`.
This verifies native-used State field wiring and preserved storage/owners,
not public stream/ABI acquisition or general scheduling.

Latest roundtrip scope: the bounded **x86 physical lazy encoder/decoder
roundtrip** passes the scoped audit at **2677/0 x64 and2724/0 x86 roots and exact
pins**. The audit binds508 inputs,25 controls (nine equivalents/sixteen semantic
rejections),12700 control-input hashes and ten guarded native records/eight
nonempty test commands. Receipt: session
`files\eob-decoder-development\eob-completion-use-case-audit.json`.
Its client covers input0..16379, levels4..9 and a32KiB Window, recovers the
encoder arena and preserves both output suffixes. The fixed decoder executes
actual owned-reader/Writer helpers and terminates on decoded EOB, with no
runtime decoded-length argument.
It complements the2656/2702 lazy-arena and2566 stored-roundtrip scopes;2514
remains the full-tranche audit. Public scheduling, generic streaming,
physical external deallocation and independent contract approval remain open.

For every finite byte sequence and supported configuration, the actual
compressor produces an RFC-conforming stream representing exactly those bytes.
For every supplied input, the actual decompressor either produces the specified
decoded prefix with correct consumption/accounting and continuation state, or
the specified typed error with its prescribed partial state. Valid complete
streams, given sufficient input/output and successful resource allocation,
must reach `StreamEnd` with precisely the RFC-decoded bytes. Malformed input
must not cause out-of-bounds access, undefined behavior, or unbounded
non-progress. Compression output need not equal another encoder's bytes.

The streaming theorem must quantify over chunk boundaries and flush operations,
relate each transition to an RFC bitstream interpreter, preserve unused output
regions and input identity, and establish progress under an explicit fair
input/output supply policy. It must not be just `Ok ==> correct`, which permits
an always-failing implementation. Allocation failure, output exhaustion,
truncation, dictionary negotiation and misuse require separate exact outcomes.
Termination is not a resource/latency guarantee.

On November23, the literal unused-output frame above was checked against a
small public-API example. A valid raw stream decodes to15 bytes, but the padded
copy also changes output offsets15..19 within the caller's64-byte buffer.
Outside-buffer canaries are preserved. The counterexample reproduces on both
Windows widths in debug and release; see `verification-results.md` and
`verus\experiments\output-frame`. This was a mismatch with the stronger planned
frame, not an established zlib API violation or memory-safety vulnerability.
The continuation keeps the target theorem and limits partial chunk stores to
logical output bytes. The counterexample now passes the strict frame check
on both widths in debug/release, and the actual permissioned partial-store
adapter and allocated caller each focus-verify1/0. Full-width stores, shared
padded reads and the raw loop now have audited experimental qualification
through1942/0 on both widths. The native match-owner join passes focused
checks and audited1944/0 unrestricted roots/pins. The padded Window join now
first passed1946/0 roots/pins, but its paired control exposed a brittle match
pointer proof. The strengthened proof now qualifies1948/0, with exact pins and
six audited controls per target, under `2026-11-23-padded-window-final`.
The subsequent Writer width-dispatch join qualifies1959/0 on both widths,
with exact fourteen-file candidate pins and six audited controls per target.
Its actual cached detector calls have unconstrained boolean specifications;
every selected copy width preserves the same byte/frame contract. This
does not establish ISA capabilities, checksum dispatch or State induction.
The whole frame theorem is not yet established.
The following Window-clone join qualifies1961/0 with the same candidate,
exact pins and six audited controls per target, preserving all storage
initialization states, metadata and source/destination ownership. Native
inflater tests now pass139 per width. No additional trusted primitive was
needed for cloning. The November24 empty-owner continuation qualifies1966/0
on both widths, with exact sixteen-file pins and six audited controls each.
It proves empty WeakSlice/Window construction, zero-capacity Writer creation,
exact zero-output stored-copy accounting and permission release. Its new
slice-pointer shape specification remains an experimental trusted addition.
Nonempty Writer construction and actual State/API ingress remain open.
The next decoder Writer handoff join qualifies1969/0 with the unchanged
sixteen-file candidate and six audited controls per width. Actual slow/fast
paths use checked take/restore operations; an allocated caller preserves bytes,
cursor and unused suffix across two handoffs with distinct empty ghost slots.
The current borrowed-permission representation rejects reusing one slot, so
arbitrary repeated State transitions remained an explicit open lifetime obligation
at that snapshot. The following owned-empty Writer representation resolves the
specific placeholder reuse restriction without adding trust: an actual allocated
caller checks repeated handoffs for any `usize` count and recovers its permission.
Fresh roots and exact pins qualify1974/0 on both widths, with seven audited controls
per target. The following Window continuation reuses the checked representation
and qualifies1976/0 roots and exact pins on both widths, with seven audited
controls each. Actual teardown uses checked Window take/release, and an allocated
caller checks arbitrary-count handoffs and permission recovery. This closes
the external empty-slot requirement for Window, not actual State/API composition
or ownership of the published State/Window allocation.

The next bounded prerequisite extracts the actual allocation-layout arithmetic
used by both `init` and `copy`. Its checked constructor proves aligned,
non-overlapping numeric State/Window ranges, all leading alignment slack,
and a positive rounded total at most `isize::MAX`; native compile-time checks
connect the size bound and alignment to the real State type. Focused module
verification passes5/0 on each Windows width. This is not a permission split,
an escaping nonempty owner, or a proof of the surrounding allocation/publication/
free callbacks. Fresh unrestricted roots and exact unchanged sixteen-file pins
qualify1981/0 on both widths, with nine audited controls and438 inputs per
target. All14 distinct guarded native/quality checks pass, including144 inflater
and eight selected C API tests per width. Evidence:
`verus\evidence\2026-11-24-allocation-layout`.
Whole-State ownership and independent trusted-model/normative review remain
prerequisites, not assumptions supplied by layout arithmetic.

The following partition tranche connects that geometry to canonical resources:
the native-used generic pointer partition splits one `PointsToRaw` into typed
State-slot, Window-slice and retained padding capabilities. Its checked reclaim
reconstructs the original domain/provenance. An allocated generic caller writes
and recovers the exact typed value while initializing/appending/releasing the
real Window, then rejoins and frees with the original deallocation token.
Module/caller focus passes3/0 and1/0 per width. The actual C callback function
pointer signature remains unsupported (a minimal focused diagnostic is
retained); scoped lender recovery does not solve persistence through published
State. Callback/header ownership, real State invariants, resource-aware copy,
and actual teardown remain explicit joins rather than invented assumptions.
Unrestricted roots and exact unchanged sixteen-file pins qualify1985/0 on both
widths, with twelve audited controls,439 source inputs and5268 control-input
hashes per target. All14 guarded native/quality checks pass, including145
inflater and eight selected C API tests per width. Evidence:
`verus\evidence\2026-11-24-allocation-partition`.

The subsequent callback investigation preserves that1985 source/candidate
qualification rather than inventing allocation permissions. On each width,
21 isolated cases pass their expected outcomes in both module-focused and
unrestricted verification: five positives, six semantic negatives, two borrow
negatives, three Rust safety/trait rejections and five language-boundary
diagnostics. Three native ABI cases also behave as expected, and the actual
resource-carrying Rust `FnOnce` caller function focuses1/0. Evidence:
`verus\evidence\2026-11-24-callback-alternatives\final-{x64,x86}` and
`selected-functions-final`; earlier attempts there are not acceptance records.
A reordered live-borrow positive counterpart also passes3/0 in focused/full
checks on each width; the otherwise identical premature reclaim rejects E0505.
Known checked C items and contracted Rust adapters work, but arbitrary
unsafe C callback pointers remain unsupported, C items do not satisfy the
tested Rust `FnOnce` bound, and no returned address supplies ownership by
itself. Local type lowering, indirect-call lowering and the API-safety
regression show why a blanket `FnPtr` acceptance or ghost-function substitution
would not be a justified fix. No verifier patch or production rewrite was
made. Next requires a reviewed ABI/safety-preserving executable call mechanism
plus explicit external allocation/free resources, header/original-base
ownership, and persistent State/Window storage. The existing independent
trusted-model review gate remains open; these probes are not a new root count.

### Conditional allocator contracts and independent work

The callback limitation applies to closing the **allocator/API ownership
theorem**, not to every outstanding proof. Continue native arithmetic, data,
ownership and streaming prerequisites that do not require unsupported callback
types. Do not equate their acceptance with closure of the callback boundary.

External allocators can be modeled conditionally through explicit callable
contracts. The standalone `verus\experiments\external-allocator` model requires
callee preconditions, exact live raw capabilities and provenance on success,
a matching allocator/context-specific release authority, and retention of
original-base/prefix resources. Failure supplies no allocation block. Its
generic typed-value client uses the actual partition/reclaim helpers and has
checked success as well as failure behavior, rather than only `Ok ==> correct`.
Concrete Rust examples show the contracts are usable without manufacturing
ownership or assuming a foreign allocator uses canonical `Dealloc`.

The standalone roots qualify22/0 on each Windows width, with15 audited cases
per width (three positives, ten semantic and two borrow/move rejections).
These counts overlap imported helpers and are not added to library-root counts.
The contract proposal has been agent-reviewed and tested; independent
normative/trusted-model review is pending. Actual C callback linkage, opaque
context binding, header load/store, callback termination/effects, persistent
State/Window ownership and actual teardown remain explicit limitations.
See `verification-results.md` for the assumption/review ledger and
`verus\evidence\2026-11-24-external-allocator\audit.json` for the accepted cases.

Independent native adapter verification has meanwhile qualified the actual
request-extent/header-placement arithmetic used by `allocate.rs`, without
requiring callback type support. Module focus passes3/0 per width. Unrestricted
roots and exact unchanged pins pass1988/0 on both widths, with15 audited
controls and440 inputs per target. All16 guarded native/quality commands pass;
each width runs16 allocator,145 inflater and eight selected C API tests
(one existing large-stream C API test remains ignored).
Evidence is in `verus\evidence\2026-11-24-allocation-geometry`.
Numeric geometry and native recovery tests do not establish provenance,
header-memory ownership or actual external allocation/free behavior.

The Rust API, zlib C API compatibility, and each dispatched hardware backend
need separate connected theorems. RFCs do not define C pointer validity, zlib
return codes, flush semantics, or allocation callbacks. These require a pinned
zlib API authority and independently reviewed compatibility decisions.

## Completion roadmap and current position

These are whole-project work packages, not equal-sized progress units.
Completed kernel subtasks and verification counts do not measure library coverage.

| Stage | Completion condition | Current status |
|---|---|---|
| 1. Scope/toolchain | Pinned authorities, target theorem and reproducible same-source verifier | Baseline established; interpretation review remains in stage8 |
| 2. Scalar Adler | Actual scalar caller, overflow/access safety and concatenation | Qualified within its documented scalar boundary |
| 3. CRC | Actual generators/combine/byte/word/braid producers refine CRC semantics | Partial; actual table/byte, cached-power generator, Rust combine/concatenation, word iteration, complete typed-word braid and fragment/default-cache composition included in unrestricted Windows x64/x86 roots (W=8/4). Physical aligned-input correspondence through `align_to::<usize>()`, other targets, dispatch, ISA and C-ABI joins open |
| 4. DEFLATE decoder | Actual input, trees, block/literal/match/history transitions and exact partial/error state | Partial: audited2514/0 includes reader/State construction, raw stored dispatch/resupply and retained-State input/output recovery with repeated buffer reuse. Subsequent supplied-resource scopes add initialized history, typed arena recovery, conditional allocation/release and metadata-preserving I/O retirement. Actual State reset/configuration is audited at2680/2727; the bounded physical lazy roundtrip at2677/2724 now terminates on actual decoded EOB, without a runtime decoded-length argument. General public ingress/loan integration, standard-I/O wrapper, cross-call dispatch induction and remaining backends remain open |
| 5. zlib/gzip wrappers | Headers, dictionaries, checksums/trailers and member/error policy | Partial:2690/2874 focused-delta integration qualifies rejected two-byte headers and optional Bad-state retry through physical State/canonical owner/arena recovery, with4/28 controls and four guarded thirteen-test zlib commands plus quality checks. Final stored payloads0..65535 remain checked with phase-bounded headers and sufficient fallbacks. The scoped theorem and assumptions are consolidated for review. The inherited cumulative-control milestone remains2690/2854. General retry induction, canonical C-header acquisition/clearing, actual callback binding, cross-phase headers, raw message publication, gzip optional fields and CRC/SIMD remain open |
| 6. Encoder | Token validity, serialization and RFC roundtrip for actual input | Partial:2514 retains raw level-zero streaming/decoder composition; scoped2566 retains allocated in-place State roundtrip/recovery for input0..65535. Latest scoped lazy roundtrip audit has2677/0 x64 and2724/0 x86 roots/pins,11/14 controls and ten guarded native records. Its x86 client binds actual caller input0..16379, levels4..9,32KiB Window, finite lazy token production, final fixed RFC wire, caller output, State write/read, full arena recovery and contracted allocation/release. Actual owned decoder helpers complete on decoded EOB, not a supplied decoded length. Complete slow-loop refill/flush induction, general decoder scheduling, public C-header/loan/callback binding and remaining profiles remain open |
| 7. Public/platform boundary | Streaming, allocation, Rust/C API, unsafe and every supported backend/dispatch join | Partial; allocator/API theorem remains open, not a blocker to independent proofs. Audited experimental roots qualify2514/0 with exact shared-slice candidate pins,17 controls per width,497 inputs and70 guarded native/quality records. Actual public entry/accounting/return/history/data_type helpers, functional stored-controller dispatch, raw terminal completion, finite paired cross-frame resupply, reader/State construction and retained-State capability recycling compose under supplied resources. B14 is repaired; enclosing public entry, heap-State ownership and public buffer-loan retirement remain open. Separate conditional allocator contracts qualify22/0 with15 audited cases per width; independent approval and actual C callback binding remain pending. The Stream allocator proxy only frames unchanged callback data. Actual x64 hash dispatch still lacks supported target-feature/capability reasoning; scalar x86 focuses2/0. Published State/header ownership, aliased inflateBack and other dispatch/backends remain open. No API ownership or ISA/cache theorem is asserted |
| 8. Assurance | Independent normative/model review plus complete frozen-source/native qualification | Scoped zlib qualification and review deliverable complete; independent approval and whole-library assurance remain open |

### Prioritized end-to-end milestone (November27)

The user requested the shortest path to an end-to-end result. Prioritize a
**conditional raw stored-stream theorem**, without renaming it whole-library
verification: level0, raw DEFLATE, scalar execution, fixed configuration,
`NoFlush`/`Finish`, explicit initialized buffer capabilities, and explicit
allocation success/failure contracts. Preserve exact input/output prefixes,
untouched output regions, suspension/finish outcomes and progress under a
stated eventual-finish/fair-supply policy. Counter ranges or modular behavior
must be explicit; the existing nonoverflow premises of pending-output proofs
cannot silently become an arbitrary-length stream theorem.

1. Close the raw-copy resource boundary without making a Rust slice over
   external input. Specify initialization, provenance, extent, nonoverlap and
   exact destination frame; retain the external ownership/stability premises
   and independent trusted-model review gate.
2. Connect those resources to the actual stored encoder's State transitions,
   direct-copy and buffered paths, and repeated entry/return. Reuse the audited
   serializers, output progress and accounting instead of expanding leaf coverage.
3. Compose the actual stored decoder path and RFC interpretation with the encoder
   trace, including chunk boundaries, exhaustion and completion. A local
   emit/parse lemma alone is not this milestone.
4. Batch unrestricted roots, exact pins, semantic controls and guarded native
   checks at integration milestones. Develop individual obligations with
   `cargo verus focus` and module/function selectors.

Defer general LZ search/tuning, non-stored encoder profiles, zlib/gzip wrappers,
dictionaries, SIMD/ISA and other backend/platform combinations, standard-I/O
wrappers and `inflateBack` while this slice is being closed. They remain required
for the original theorem. The C callback binding and independent assurance gates
are not discharged by a conditional owned-buffer result.

The first production-path check reproduced a debug overflow in the stored
direct-copy `total_in += len` update using a seeded boundary counter.
It now reuses the audited wrapping input-settlement helper, preserving
copy-before-checksum and pointer-before-counter order. Native encoder179/177,
four target/profile boundary modes, format and strict lint pass. This fix is
development after the2294 snapshot, not retrospectively covered by that audit.
The speculative general-LZ tuning investigation is deferred; no LZ source
change or claimed counterexample resulted from it.

The next conditional boundary now has a complete five-function root: the
production direct-copy wrapper and its copy/input-accounting composition
verify5/0 per width, with one equivalent and three semantic controls.
Evidence is `verus\evidence\2026-11-27-raw-input-copy-composition`.
An isolated `Q:\src\verus-raw-copy` candidate supplies a new explicitly trusted
byte-copy contract; its source stability/ownership premises and independent
review are not discharged. The original candidate and2294 audit remain intact.
Native encoder179/177 and release counter regressions pass after integration.
The buffered Window input join then verifies75/0 per width with dependencies,
one equivalent and six semantic controls under
`verus\evidence\2026-11-27-window-raw-input-composition`. It preserves exact
subrange initialization, outside contents, ownership and input accounting.
Native encoder181/179, release Window regressions and quality checks pass.
Next connect actual stored State/entry-return and its remaining output/history
resource transitions; neither conditional root is the end-to-end milestone
or additive whole-library coverage.

The actual stored Window-to-output operation and both stored payload output
counter updates then qualify in a77/0 root per width, with one equivalent
and nine semantic controls:
`verus\evidence\2026-11-27-window-raw-output-composition`.
Output totals now have an explicit modular contract in these paths, while
Pending's separate nonoverflow premises remain unchanged. Native encoder183/181,
release output regressions, both no-std checks and quality checks pass.
Consumed-input history-tail recovery then qualifies79/0 per width, one
equivalent79/0 and twelve semantic controls78/1 under
`verus\evidence\2026-11-27-input-tail-composition`. Both actual stored-history
branches recover and copy the initialized suffix using canonical input
permissions and a checked modular retreat, without adding a trusted API.
Native encoder185/183, two release tail tests per width, both no-std checks
and quality checks pass. These counts overlap the preceding roots.
The actual direct stored-header operation subsequently qualifies2297/0 broad
roots and exact pins per width, with six audited controls,468 inputs and38
guarded native records under
`verus\evidence\2026-11-27-stored-direct-header-qualified`.
This includes canonical header patching and physical LEN/NLEN readback.
The actual State header/output successor passes2304/0 unrestricted roots and
exact pins per width, plus40 guarded native records, six controls and a completed
audit binding472 inputs under
`verus\evidence\2026-11-27-stored-state-output`.
It preserves every non-writer field of the production State and composes
header output with exact five-byte progress, output framing and explicitly
bounded counters. Untouched CRC data is opaque; no SIMD operation is assumed.
The following actual State sliding and direct-copy history retention now
preserve the exact Window contents and scalar/history ownership frame.
Its combined State/history module focuses9/0 on x86; full roots and exact pins
with the separate raw-copy candidate pass2310/0 per width. All42 guarded native
records, six controls per width and the final audit pass under
`verus\evidence\2026-11-27-stored-state-history`.
The audit binds474 inputs and2844 control-input hashes per width. Its native
receipts explicitly select the x86 acceptance with `-NativeAcceptanceTarget x86`.

Post-snapshot development now checks actual direct/buffered block selection,
positive-payload-or-final progress and buffered canonical emission/cursor
settlement. Four actual Stream methods join pending flushing, raw direct input,
Window payload output and raw buffered refill, preserving unrelated Stream/State
fields and exact byte/resource frames. Combined State/history/Stream focus
passes18/0 on x86; the four Stream methods focus4/0 on x64. Native driver calls
use these methods; native checks and the refill/output guard regression pass.
Unrestricted successor roots and exact pins pass2321/0 per width, with all44
guarded native records and six controls per width passing the final audit under
`verus\evidence\2026-11-27-stored-stream-transitions`.
The audit binds479 inputs and2874 control-input hashes per width.
An opaque allocator-data proxy frames unchanged callback values without calling
them or manufacturing permissions. Post2321 development now joins actual
buffered sliding/refill: it preserves the unemitted queue and appends exactly
the consumed input prefix, with full Window and scalar frames. Combined x86
focus passes20/0 before a further actual Stream header/output join; all six
current Stream methods focus6/0 on x64. Native encoder192/190 and queued-byte
boundary regressions pass. The following actual direct-payload/header composition
now checks a complete physical stored block sourced from Window plus external
input, with canonical RFC bitstream, resource frames and exact accounting.
Combined x86 focus passes23/0; native encoder193/191 and strict lint pass.
The complete block focuses1/0 on x64, and three release Stream regressions pass
per width. Its unrestricted integration roots pass2327/0 per width under
`verus\evidence\2026-11-27-stored-direct-stream` (`-StoredDirectStream`), with
exact pins, six controls per width and44 guarded native records now audited.
The audit reconciles2880 control-input hashes per width.
Post2327 development proves the production raw direct loop's chronological
canonical-block trace, FIFO input/Window intervals, output guards, bounded
accounting, correct final selection and output-decreasing termination.
The trace module focuses4/0 x64 and the composed root26/0 x86; native
encoder194/192, four release Stream regressions per width and strict lint pass.
These loop changes are outside the frozen2327 hashes. Their unrestricted
successor roots pass2330/0 per width under
`verus\evidence\2026-11-27-stored-direct-batch` (`-StoredDirectBatch`);
exact pins and all44 guarded native records pass. Control retries retain the
same rlimit40 and whole-crate scope but stop diagnostics after the first
semantic failure; the initial attempts hit resource exhaustion while seeking
additional errors and remain unaccepted.
Post2330 work connects the production direct loop to actual history retention,
preserving its original-input wire trace and proving exact Window bytes and
metadata. Composed focus passes27/0 per width; native encoder195/193, five
release Stream regressions per width and strict lint pass. These changes are
not part of the frozen2330 qualification.
The2330 control retries and final audit now pass, with2880 reconciled
control-input hashes per width and all44 native records. The failed
additional-error searches remain preserved and unaccepted.

Subsequent buffered fallback binds the physical output prefix and retained
Pending suffix to one canonical frame and the remaining Window queue. A
sequence lemma joins it to the direct trace. The production raw level-zero
`NoFlush`/`Finish` driver now composes these actual branches and their
`BlockState` outcomes, with a complete original-input output-plus-Pending trace.
Composed focus passes30/0 per width; native encoder197/195, seven release Stream
regressions per width and strict lint pass. Public-API fragmented-supply
roundtrips include empty input and multiple maximum-size blocks.
Unrestricted raw-driver roots pass2334/0 on both widths with483 frozen inputs.
Exact pins pass2334/0 per width and all44 guarded native/quality records pass.
Both six-case control suites and the final audit pass, reconciling2898
control-input hashes per width under
`verus\evidence\2026-11-27-stored-raw-driver` (`-StoredRawStream`).

The shortest remaining path is the actual public controller (validation,
pending drain and status transitions), State construction and repeated
entry/return, followed by actual stored decoding and fair-supply/RFC composition.
The current driver theorem assumes supplied canonical resources, stable input,
an empty aligned Pending queue and bounded counters; runtime roundtrips do not
close the formal streaming or decoder obligations. General profiles stay deferred.

Post-freeze actual raw-controller drain, rejection, status and return transitions
now compose with that driver. A repeatable State invariant permits nonempty
Pending and the reset last-flush sentinel-2; output plus next Pending preserves
old Pending followed by the new canonical trace. Controller focus5/0 and composed
State/Stream focus35/0 per width pass at rlimit40, with native encoder199/197,
nine release Stream regressions per width and strict lint. The common public
pointer/output validation and error-message assignment remain outside this
checked method. Next are cross-call history induction and actual decoder/fair-supply
composition; State/resource acquisition and public boundary validation remain
explicit obligations.

The conditional history base and checked actual-controller call client now
preserve a global canonical frame sequence: accepted input equals encoded payloads
plus the queue; canonical wire equals emitted bits plus Pending. At StreamEnd
there is no pending/queued suffix. Already-finished calls only drain Pending,
without accepting input or creating another frame. Composed focus43/0 per width
passes. This does not acquire State/buffer resources or prove the environment's
resupply policy, decoder execution or fair-supply termination. Unrestricted roots
pass2347/0 per width with485 frozen inputs. Exact pins pass2347/0; all six controls
per width pass (equivalent2347/0, five negatives2346/1), and all44 guarded native
records pass. The completed audit under
`verus\evidence\2026-11-27-stored-controller-history` reconciles2910 control-input
hashes per width. This controller/history snapshot precedes the roundtrip below.

The post-freeze actual stored-header/cache-clear and payload-copy routines now
have checked contracts. A complete-buffer executable decoder-method client
follows BFINAL across canonical frames and proves exact payload appending,
termination, next-input preservation and untouched output tails. Joined with the
completed encoder history, it reconstructs exactly the accepted input under
supplied-input/output capability and sufficient-output premises. Composed focus
passes58/0 per width; native inflater165/165 and two release decoder regressions
per width, formatting and strict lint pass. New unrestricted roots and exact pins
pass2362/0 per width with487 inputs under
`verus\evidence\2026-11-27-stored-roundtrip`. All44 guarded native records and all
six controls per width pass (equivalent2362/0, five negatives2361/1). The completed
audit reconciles2922 control-input hashes per width.

The subsequent actual inflater State definition, stored-start/copy methods and
block-header/BFINAL update are now extracted without changing native field
order/alignment. A checked canonical-frame client executes these State methods,
preserving all unrelated fields including the borrowed header. Composed
focus passes67/0 per width at rlimit40. The full native
libraries410/407 (one x86 ignore),16 selected C API tests per width, both no-std
checks and quality gates pass; later header extraction also passes165 inflater
tests per width. These post2362 changes do not yet establish the outer Mode
dispatcher or cross-call resource/suspension policy.
Their unrestricted roots pass2372/0 per width with491 inputs under
`verus\evidence\2026-11-27-stored-decoder-state` with `-StoredDecoderState`.
Exact pins pass2372/0 per width and all44 guarded native records pass. All six
controls per width pass (equivalent2372/0, five negatives2371/1). The completed
audit reconciles2946 control-input hashes per width.

The post2372 actual BFINAL guard/alignment and its State-frame client now compose
70/0 per width, preserving following input and unrelated State/output. All165
native inflater tests per width, strict lint and formatting pass. The original
flag-mask debug assertion remains present and proved. This does not yet compose
the other Mode transitions or the outer return/resource policy.

The actual Stored/CopyBlock dispatcher is now checked too, including partial
header versus invalid length, Trees/output yields and next-Mode selection.
The canonical State-frame client calls this actual dispatcher in NoFlush/Finish
mode. Composed focus passes72/0 per width;165 existing inflater tests per width
and two new debug/release dispatcher regressions per width pass, with strict lint
and formatting. Remaining shortest-path joins are the enclosing Mode/return
controller and formal cross-call resource resupply/fair-supply termination.

The dispatcher snapshot now passes unrestricted roots and exact pins2377/0 per
width with492 inputs and all44 guarded native records under
`verus\evidence\2026-11-27-stored-dispatch`. All six controls per width pass
(equivalent2377/0, five negatives2376/1); the completed audit reconciles2952
control-input hashes per width. This is the latest fully audited snapshot.

After this freeze, an executable complete-buffer State loop composes repeated
frames, preserves unrelated State and unused output, and reconstructs the
accepted encoder input. Its runtime termination follows BFINAL; a decreasing
ghost frame sequence proves termination. It initially composed76/0 per width.
The actual TypeDo dispatcher is now extracted and checked too, including final
alignment/Check transition, incomplete header, all block kinds, fixed-table
selection and Trees yield. The State frame/stream client executes it and requires
an initially clear BFINAL flag. Composed focus passes78/0 per width at rlimit40.
Native inflater167/167 and two new TypeDo regressions in debug/release per width
pass, with strict lint and formatting. These developments are not in2377.
They do not yet prove the enclosing local-mode commit, return/message handling,
raw terminal modes, or public/fragmented-call resource scheduling.

Subsequent checked actual Type policy, publication/error/return methods and
Length termination compose83/0 per width; the raw completed-history client
returns StreamEnd with published Done. Actual State input/output resupply and
the exhausted-input CopyBlock resumption client then compose86/0 per width
(State/client28/0 x64). These preserve cached bits, retire the previous output
owner, copy the exact minimum budget and publish Type or CopyBlock. Native
inflater171/171, terminal/resupply regressions, selected C API and quality checks
pass. New unrestricted qualification uses `-StoredDecoderControl` under
`verus\evidence\2026-11-27-stored-decoder-control`: unrestricted roots pass2391/0
per width with495 frozen inputs and verifier/runtime exits0. Exact pins also
pass2391/0 per width and all48 guarded native records pass. All six controls per
width and the final audit pass, reconciling2970 control-input hashes per width;
2391 is now the latest fully audited snapshot. Public capability acquisition,
same-buffer recycling, header-fragment schedules and full fair-supply induction
are not covered by this conditional exhausted-input client.

After the2391 freeze, the stored-header path now carries exact cached-bit
conservation on incomplete/invalid LEN/NLEN through all three actual helper
layers. A checked State resumption client preserves partial aligned header bits
across supplied input, publishes Stored/CopyBlock/Bad and frames output/error
state. Composed focus passes87/0 on both widths. A regression covers
each partial byte split, empty offers and both valid/invalid suffixes in debug
and release per width; strict lint/format pass. This is a repeatable step, not
yet an arbitrary-offer stream induction or an API capability theorem.

Output-only resumption now preserves unread input while retiring a full output
owner; its function focus passes1/0 per width. The combined three resumption
clients also prove strict progress for positive useful input/output offers.
Composed focus passes88/0 per width. Zero offers may still yield without
progress, so eventual completion requires an explicit supply assumption.

The checked finite LEN/NLEN schedule now executes actual resumption over a
supplied four-byte input capability. It preserves the exact offered prefix,
handles zero offers, and decides the header after at least four nonzero offers.
The executable loop terminates by the finite offer count; it does not assume
every offer makes progress. Composed focus passes91/0 per width. The subsequent
finite payload-input schedule retains a sufficiently large output Writer,
preserves exact copied prefix and unused output, and completes after at least
the initial payload length in nonzero offers. Zero offers are allowed.
Composed focus passes93/0 per width. Output-resupply schedules and whole-stream
fair-supply composition remain separate joins.

Body, frame, multi-frame and completed encoder-history clients now compose
100/0 per width. The executable stream loop follows BFINAL and preserves exact
accepted-input reconstruction, consumed-byte count, State framing and untouched
output. The actual native-used checksum-selection predicate, extracted unchanged,
then composes101/0 per width and justifies the raw Check-to-Length policy.
Native inflater174/174 tests per width, two scheduling regressions in both
debug/release widths, strict lint and formatting pass.
This is conditional on a supplied shared input region, enough retained output
space and sufficiently many positive header/payload offers per frame. Zero
offers are permitted; arbitrary cross-phase public chunks, output replacement
and ownership acquisition are not established. New frozen qualification uses
`-StoredDecoderSchedules`: unrestricted roots and exact pins2406/0 per width,
495 inputs and50 guarded native records pass. Six controls per width and the
audit also pass, with2970 reconciled control-input hashes per width;2406 is
the fully audited input-schedule milestone.

The post2406 output-owner schedule returns retired and unused Writers, preserves
input/output chronology and proves completion from sufficient aggregate output
capacity. Empty output and partial/absent input are handled explicitly. The
retained-output drain client first uses the current Writer and then replaces it;
copied bytes plus residual capacity are conserved. Composed focus passes107/0
per width; the native prefix/owner/guard regression passes all four profiles,
lint and formatting. Simultaneous input/output payload induction then composes
111/0 per width, preserving owner identities, untouched tails, aggregate output
bytes and capacity. The body-level header/payload resource join passes1/0 in
x64 function focus, with the combined regression passing all four profiles.
The frame, BFINAL-driven stream and completed encoder-history clients now join
finite input offers to output-owner replacement, composing118/0 per width.
They reconstruct all accepted bytes across retired/current Writers, return unused
owners, conserve capacity and preserve unused tails through Done/StreamEnd.
Native multi-frame IO coverage includes empty nonfinal/final frames, both raw
flush modes, zero offers/capacities and existing prefixes; all four profiles,
lint and formatting pass. Frozen `-StoredDecoderIo` roots/pins pass2423/0 per
width with496 inputs and52 guarded native records. Corrected controls and final
audit pass, reconciling2976 control-input hashes per width;2423 is the IO milestone.
The shortest conditional supplied-resource raw stored roundtrip is now checked
through this finite phase-separated schedule. This is not arbitrary public
cross-phase chunking, public capability acquisition/recycling, or a checked
enclosing production controller/accounting loop; those remain the next joins.
The next actual public exit-accounting extraction composes121/0 per width;
an actual State stored-copy/accounting client passes1/0 in x64 function focus.
Native regressions pass. The equivalent final-return policy is also extracted;
expanded composition passes123/0 per width. The policy uses variant patterns
instead of ordinary enum equality, with an exhaustive native comparison against
the original predicate. These changes remain outside2423.
Actual public call-entry setup and a supplied-resource CopyBlock resume client
then compose126/0 per width. Adding the native window-update policy and
checksum-disabled output-history join brings composition to128/0 per width.
The client proves typed progress/counts and bounded Window history when supplied
input or output cannot finish the pending payload. Actual data_type encoding
passes control-module focus8/0 on x64; expanded composition passes130/0 per width.
These are explicit supplied-State/Window/IO premises, not public capability
acquisition or verification of the enclosing dispatch loop. Native181 inflater
and11 selected C API tests per width, new entry/history regressions and quality
checks pass. These changes are then qualified by `-StoredDecoderCalls` with unique
preflighted
controls for final-return policy and actual output-history bytes. Its unrestricted
roots and exact pins pass2435/0 per width;54 main plus2 control-flow guarded native
records pass with nonempty test selections. All six controls per width pass
(equivalent2435/0, five negatives2434/1), and the final audit reconciles2982
control-input hashes per width. This closes2435, superseded by2440 below.
The later actual Stored/CopyBlock branch disposition is extracted and reused
by production dispatch and the supplied CopyBlock client; module focus passes3/0
on x64. Native182 inflater and11 selected C API tests per width, the branch
regression in both profiles and quality checks pass. The entire dispatch loop
and public ownership acquisition are not established by this smaller join.
That branch composition passes131/0 per width. The supplied CopyBlock client
is then generalized to raw BFINAL completion under NoFlush/Finish, including
StreamEnd, exact counts/data_type and preserved tails; composition passes132/0
per width. The actual-dispatch completion regression passes debug/release per
width, lint and format. The supplied call helpers still are not a proof of
the enclosing production dispatcher or public resource acquisition.
Finite output-owner resupply through this call client then composes134/0 per
width. With supplied BFINAL State/input, full-remaining-payload offers and
sufficient aggregate empty Writer capacity, it proves Done, exact chronological
output, unused owners and cumulative native-width counts. Its repeated actual-
dispatch regression passes both profiles per width, lint and format. Generalizing to finite paired input/output offers,
including zeros, composes135/0 per width. Completion requires sufficient summed
pairwise minima of offered input and output capacity; separate resource totals
alone are not assumed sufficient. The actual-dispatch regression and quality
checks pass. Nonfinal/header-crossing calls and public acquisition remain open.
New `-StoredDecoderCallIo` frozen unrestricted roots pass2440/0 per width with497
inputs. All58 main plus2 control-flow guarded native records pass with nonempty
test selections. Exact pins also pass2440/0 per width. All six controls per width
pass: equivalent2440/0 and five semantic negatives2439/1. The final audit
reconciles2982 control-input hashes per width. This closes2440, superseded below.
Post-freeze supplied partial/invalid stored-header calls then compose137/0 per
width, with newly consumed pointer/count deltas, cache preservation, unchanged
output ownership/totals and exact DataError/BufError publication. Reader producer
focus passes1/0 per width; native cached-header regressions pass all four profiles,
lint and format. The header client supplies zero-size Window geometry and does
not yet join successful header-to-payload transitions.
The following extension joins successful nonempty headers ending exactly at
the call's input boundary to CopyBlock suspension under NoFlush/Finish, bringing
composition to138/0 per width. The expanded native regression passes all four
profiles, lint and format. Empty successful blocks and header-crossing input
offers remain outside this call-level contract.
Composing a canonical nonempty final body's header call with paired payload
calls then passes139/0 per width. One supplied backing permission covers the
four-byte header and payload; the theorem includes exact owner/tail preservation,
Done and native-width totals including header input but only payload output.
Initial block-tag/BFINAL acquisition and public State ingress remain premises.
The subsequent supplied final-tag call acquires BFINAL from the canonical byte
through actual type dispatch and stored starvation. Reader producer focuses1/0
per width and tag client focus3/0 on x64 pass. Complete nonempty final-frame
tag/header/paired-payload call composition then passes143/0 per width, including
exact all-header input counts, payload output, Done and owner/tail preservation.
Its actual-dispatch regression passes all four profiles, lint and format.
This closes the block-tag premise for that client, not public State acquisition
or the enclosing dispatcher; it remains outside frozen2440.
The empty-final-body extension then composes144/0 per width, including immediate
StreamEnd from the header call, no payload offers and unchanged unused output
owners. All13 stored-dispatch regressions pass in all four profiles with lint
and formatting. Nonfinal and arbitrary header-crossing call induction remains.
Nonfinal exact-boundary calls are then included: header and CopyBlock completion
proves next-tag starvation in TypeDo, while final completion proves Done. The
generalized finite paired schedule and canonical empty/nonempty frame client
compose145/0 on both widths; all13 native stored-dispatch regressions pass all
four profiles plus lint/format. Multiple-frame call induction, arbitrary
header-crossing chunks, enclosing dispatch and public acquisition remain open.
Fresh `-StoredDecoderFrames` unrestricted roots/exact pins pass2450/0 per width,
with497 inputs and whole-crate markers, under
`verus\evidence\2026-11-28-stored-decoder-frame-calls`. All62 main plus2 control-flow
guarded native records pass, with56 nonempty test commands. All six controls per
width pass (equivalent2450/0, five negatives2449/1), and the final audit reconciles
2982 control-input hashes per width.2450 is now latest fully audited.
Post-freeze body/frame contracts expose the complete retired-output prefix,
including the empty header Writer, as a prerequisite to multi-frame call
induction. The schedule module passes22/0 per width with no runtime/trust change;
this is outside frozen2450.
The subsequent completed-history client composes a finite frame-supply vector
through actual tag/header/payload call helpers, including empty and nonfinal
frames, and reconstructs the encoder's accepted bytes. It proves Done, all-wire
input totals, payload-only output totals, valid retired Writers and exact unused
output prefixes. Schedule focus25/0 on x64 and full stored composition148/0 on
both widths pass at unchanged rlimit40 after extracting a checked wire-interval
lemma. All14 stored-dispatch regressions pass all four profiles, lint and format.
This closes the phase-separated multi-frame call-induction prerequisite, not
the production enclosing dispatcher, arbitrary cross-phase chunks or public
capability ingress/recycling. A global indexed owner/tail frame can also be
strengthened from the existing per-frame guarantees. These changes remain
outside the fully audited2450 snapshot.

Successful cached-header calls now cross LEN/NLEN into payload with exact new
input/output accounting, conditional history updates and final input-tail
preservation. Nonfinal offers remain bounded at their body end. Parent focus
passes148/0 per width; all15 stored-dispatch tests pass all four profiles.
The subsequent actual TypeDo disposition helper is shared by production dispatch
and the call clients: continuation, starvation, fixed-tree yield and invalid-type
publication are checked. Full stored composition passes149/0 per width;188 native
inflater tests,2 release type tests and11 selected C API tests pass per width,
plus lint/format. These are post2450 development results, not a proof of the
enclosing dispatcher or unrestricted cross-phase scheduling.
Header/payload crossing is now composed through the body/frame/history callers:
the header call contributes actual copied bytes to output and capacity accounting,
and subsequent paired calls reoffer any unconsumed suffix. Header-call completion
may leave all later outputs unused. Schedule focus passes25/0 on both widths and
all15 stored-dispatch tests pass four profiles, lint and format. The supplied
multi-frame theorem is no longer restricted to zero payload in header calls;
tag boundaries and arbitrary partial-header call scheduling remain separate joins.
The2454/0 history-call roots and exact pins now pass both widths;70 guarded
native/quality records pass, with62 nonempty test commands. All six controls per
width pass (equivalent2454/0, five negatives2453/1), and the final audit reconciles
2982 control-input hashes per width.2454 is latest fully audited. Subsequent controller review
found and repaired B14: a parsed stored header under Trees must resume in
CopyBlock, not Stored. That behavior was already wrong in the pinned original
main and was mirrored by the old disposition contract. The corrective function
focus and native/C API regressions pass; the fix is outside frozen2454.
The corrected parent composition passes149/0 on both widths. The subsequent
actual shared Type/TypeDo/Stored/CopyBlock loop proves conditional termination
and reader/output ownership framing in x64 function focus2/0, with parent
composition151/0 on both widths. Native189 inflater,
16 traced-release stored and12 selected C API tests pass per width, plus quality
checks. The subsequent functional join passes162/0 per width: the real loop
refines a terminating bit-level interpreter, including exact output/remainder,
BFINAL, payload length, exit/publication and diagnostics. Supplied tag, header
and payload calls now use that controller, connecting the existing finite
frame/history schedules to it without weakening their contracts. Native and
quality checks remain passing. The rest of the enclosing dispatcher/public
resource boundary remains open; this work is outside frozen2454 and does not
self-certify normative/model approval.
Unrestricted controller roots and exact pins now pass2467/0 per width, with
497 inputs and70 guarded native records. Qualification is not accepted:
both control runs reject the stored-Yield/B14 case because it also exhausts
the controller-loop rlimit40. The other seven cases have their expected counts.
An isolated x86 probe with per-function prover isolation rejects only the
intended defect (2466/1) at unchanged rlimit40. The live controller focuses12/0.
Fresh terminal/history roots and exact pins now pass2469/0 per width with497
inputs. All9 controls per width and70 guarded native records pass; the audit
reconciles4473 control-input hashes per width.2469 is latest fully audited.
Evidence: `verus\evidence\2026-11-28-stored-decoder-terminal\audit.json`.
The next complete-buffer join passes163/0 per width: canonical frame/history
induction lets the State stream client call the real controller once for all
frames and retain an arbitrary input tail. Non-fixed table descriptors are
preserved explicitly. This proof-only continuation is later than frozen2467.
The next shared raw Check/Length terminal helper connects the production outer
dispatcher and proof clients without duplicating completion glue; composition
passes164/0 per width, with189 inflater,16 traced-release stored and12 selected
C API tests passing per width and quality checks. Wrapped/other continuations
are unchanged. Actual public entry/accounting and resource acquisition remain
open; this continuation is also outside frozen2467.
Both later joins are included in the audited2469 snapshot.

The subsequent stored composition passes174/0 per width. A frame cursor joins
tag/header/payload prefix calls and resumptions through the production
controller and shared accounting helpers. Arbitrary paired within-frame input/
output schedules now preserve exact bytes, retired/unused output owners,
untouched tails and modular totals, with completion under the sufficient
budget `sum(min(input_offer, output_capacity)) >= frame_wire_length`.
Zero offers and capacities are allowed; the budget is deliberately conservative.
Both widths pass18 traced-release stored regressions and strict lint passes.
CrossPhase qualification is audited:2479/0 roots and exact pins per width,
497 inputs,11 controls per width (equivalent2479/0; ten negatives2478/1),
70 native records and62 nonempty test commands. The audit reconciles5467
control-input hashes per width:
`verus\evidence\2026-11-28-stored-decoder-cross-phase\audit.json`.
2479 is the latest fully audited snapshot.
The subsequent complete-history caller connects arbitrary within-frame
schedules to the encoder's accepted byte history and proves raw Done, exact
retired/current output concatenation and modular public totals across all
frames. Stored composition passes176/0 per width;18 stored native regressions
pass per width. Calls are still capped at frame boundaries.
CrossPhaseHistory qualification is audited:2481/0 roots and exact pins per
width,12 controls per width (equivalent2481/0; eleven negatives2480/1),
497 inputs,70 native records and62 nonempty test commands. The audit
reconciles5964 control-input hashes per width:
`verus\evidence\2026-11-28-stored-decoder-cross-phase-history\audit.json`.
2481 is now latest audited.
Post-audit initial calls spanning arbitrary multi-frame prefixes compose179/0
per width, with19 stored native regressions per width. Exact prefix output,
completion/suspension and public accounting are checked. Cached-header/payload
normalization, cursor refinement/progress/suffix lemmas and the physical resumed
call now compose into `supplied_cross_frame_calls`. The complete stored
composition passes191/0 on both widths, with20 stored native regressions per
width. Calls may cross any frame boundary; the finite paired supply must satisfy
`sum(min(offer, output_capacity)) >= wire_length`, with byte-sized schedule
offers (the individual resumed call permits `u32::MAX`). Exact output, completion,
modular counters and retired/unused owner framing are checked. This newer work
is now qualified as the CrossFrame replacement for2481.
CrossFrame roots and exact pins now pass2496/0 per width, and70 guarded native
records pass with62 nonempty test selections. All13 controls per width pass
(equivalent2496/0, twelve negatives2495/1); the audit reconciles6461 hashes per
width. This is the preceding2496 audit, under
`verus\evidence\2026-11-28-stored-decoder-cross-frame\audit.json`.
Subsequent development widens schedule offers to `u32` (2/0
per width) and constructs the resumed-call writer from an explicit borrowed
output capability (1/0 per width). These later changes are outside frozen2496.
Their composition passes193/0 per width. Terminal State teardown with output
capability recovery composes195/0 per width; an extension returning the unchanged
input capability also focuses1/0 on both widths. The client
requires empty initial Writer/Window resources and capacity at least wire length;
it does not prove recycling with a retained State. The subsequent isolated
shared-slice candidate supplies only non-null/aligned shared `as_ptr` shape:
vstd2354/0 per width and nine pointer regressions pass, without independent
model approval. Actual empty reader construction now focuses1/0 per width and
the reader module38/0 per width. The shared State initializer frames a supplied
CRC-fold value and focuses1/0 on x64. A constructor-to-terminal resource client
focuses2/0 on x64: actual empty State/Writer/reader construction and shared raw
Head normalization discharge the former preconstructed-State premise, then
both input/output capabilities are returned. Empty Window ownership is allowed.
Native194 inflater tests per width, lint and formatting pass. New
`StoredDecoderConstruction` unrestricted roots pass2505/0 on both widths,
including construction and recovery. Exact pins also pass2505/0 per width
and all70 guarded native/quality records pass. Fifteen controls per width
match expectations (one equivalent2505/0, fourteen negatives2504/1); the final
audit reconciles7455 control-input hashes per width. All62 test commands select
nonzero tests. The2505 Construction snapshot is retained under
`verus\evidence\2026-11-28-stored-decoder-construction\audit.json`. A subsequent proof-only
client connects completed encoder `history_valid` directly to constructed
decoder recovery (1/0 per width), deriving physical wire equality rather
than requiring it separately. Returning the actual controller status now
exports `StreamEnd` as well; full stored composition passes200/0 per width.
These extensions are outside frozen2505.
A subsequent detached-reader client focuses2/0 per width, retaining the exact
cache through actual `new`/`prime` but returning an independent lifetime and
empty input view (clean cache/count<64). The actual strengthened priming
contract focuses1/0 per width. This is a checked prerequisite to retained-State
recycling, not that theorem itself. A following State reconstruction returns
the retired Writer separately, allowing local loan settlement while retaining
the new State. `recycle_history_call` focuses1/0 per width and returns resumable
State plus both input/output capabilities, exact output/cursor/code/counters,
under owned-empty-Window/no-header premises. The following reuse loop focuses2/0
on x64: all remaining input is offered with a fixed nonzero output capacity;
strict input progress establishes termination, with an exact logical trace
of actual written chunks and a physical high-water suffix frame. A constructor
wrapper and full stored composition pass208/0 on both widths. Public heap/API
integration and other retained-State profiles remain open.
The outer public entry and capability acquisition/recycling remain open;
this is not an allocator/API ownership theorem.

The shortest remaining path connects checked nonempty-Window resupply to
public I/O loan retirement, heap-State ingress and Stream write-back.
`inflate::init` installs 32832 bytes of Window storage even for raw streams;
the live constructor client now includes that initialization, history updates
and lifetime rebinding. The recycling milestone has2514/0 unrestricted roots and exact pins on both
widths, with70 passing guarded native/quality records and62 nonempty test
commands. All17 controls per width pass (equivalent2514/0, sixteen negatives2513/1);
the final audit reconciles8449 hashes per width.2514 is the latest audited
snapshot, under `verus\evidence\2026-11-28-stored-decoder-recycling\audit.json`. Subsequent live
work verifies owned Window lifetime transfer on both widths, and nonempty
State detachment/resumed calls/resource recovery on x64. Repeated-call
history-suffix composition focuses2/0 on x64 at the unchanged rlimit40 after
isolating suffix algebra and hiding the frame-cursor definition. An actual
nonempty Window initialization client now composes with the stored module
at211/0 on both widths; the Window module passes23/0 per width. The proof
client's explicit I/O detachment must also be
connected to public return semantics: the current public `inflate` retains
its Reader/Writer fields, so the client's returned capabilities alone do not
prove public buffer-loan retirement.
The following supplied-arena lifecycle composes213/0 on both widths: actual
partitioning, Window initialization, typed State-slot write/read, decoding,
completed-State write/read and full arena recovery. Original allocation base
and size are framed through calls and recovered from completed State. Explicit
layout/resource premises remain; C allocator calls and public ABI/loan joins
are not supplied by this client.
The next conditional allocator composition passes217/0 on both widths. It
joins the existing callable allocation/release contracts to the arena client:
failed allocation returns `MemError` with unchanged buffers and no output;
successful allocation reaches `StreamEnd`, observes the accepted payload,
reclaims the arena and passes its original base/size/release authority to
the contracted free operation. Guaranteed-success allocators cannot be
implemented by an always-failing decoder under this contract. Actual C
callback binding, independent contract/model approval and the public return
loan protocol remain open. Fresh guarded development roots pass2525/0 on both
widths with499 inputs and successful native harness execution under
`verus\evidence\2026-11-28-stored-allocator-development`. This is post2514
development, not a new audit.
Four frozen-source focused controls per width pass: equivalent4/0 and three
semantic negatives3/1 for false allocation success, wrong release base and
lost input totals. Existing native allocation/controller tests pass3/20 per
width. No C ABI or public buffer-loan assumption was added to obtain these
results.
The supplied-resource theorem does not establish actual public API acquisition.
Independent model approval remains an external gate.

The next live continuation strengthens the final physical reused-buffer
prefix to the exact accepted-payload suffix and composes metadata-preserving
I/O retirement. Actual Reader/Writer/State retirement helpers discard access
permissions but preserve raw pointers, cache and cursors; storage access is
forbidden until the actual input/output replacement helpers reactivate them.
The repeated decoder loop, initialized Window, typed arena and allocator
client compose218/0 on both widths with this representation. Native public-call
setup tests pass3 per width, with strict lint/format. This removes the
conditional client's former clearing/reconstruction mismatch. The public
entry/return proof and C ABI integration still need to invoke or account for
this checked representation transition; they are not established by the
client alone.
Guarded development roots pass2530/0 on both widths with499 source inputs
and successful native harness execution under
`verus\evidence\2026-11-28-retained-io-development`. This is not a new full
qualification audit;2514 remains the audited baseline.
Six frozen-source focused controls pass per width: equivalent1/0; four0/1
rejections for wrong cursor, dormant output/input access and cleared input
metadata; and a1/1 rejection for the lost final-buffer cursor.

### Bounded Finish roundtrip (November30)

`bounded_finish_roundtrip` in `verus\experiments\stored_decoder_state_cases.rs`
connects an actual encoder execution to constructed, ownership-recovering
decoder execution. It quantifies over every input of length0..65535, not one
fixed test vector. Unlike the preceding history-consuming clients, its caller
does not supply a successful encoder outcome, canonical wire, or completed
history. The actual level-zero controller produces these facts.

The selected use case starts with a valid raw encoder State in `Init`, an empty
queue/Pending buffer, initialized immutable input and disjoint writable
resources. One `Finish` call has at least `input_length + 5` bytes available;
the decoding buffer has at least that capacity too. Existing encoder counter
nonoverflow premises remain explicit. A checked sufficient-budget implication
now propagates through the real direct loop, history retention, raw driver,
controller and chronological-history caller. It guarantees `StreamEnd` and
exactly five header bytes plus the payload, including empty input and the
65535-byte block limit; this is not merely `StreamEnd ==> correct`.

The connected client then constructs the decoder State and invokes the actual
stored controller/terminal path. It guarantees `StreamEnd`, complete consumption,
exact original decoded bytes, exact input/output totals, unchanged input,
untouched encoded/decoded suffixes, and recovery of both buffer permissions.
All runtime algorithms remain the production helpers. The new changes add
contracts and checked proof steps, not an alternate executable codec.

This closes a **bounded supplied-state function-call use case**, not the entire
November27 streaming milestone. Encoder State allocation/initialization and
teardown, enclosing public Rust/C entry points, arbitrary streaming schedules,
other profiles and independent normative/trusted-model approval remain outside
this theorem. In particular, native public-API tests are not a formal proof of
the public initializer. No new trusted primitive or verifier patch was added.

Initial x64 focus passes1/0 for the connected client and5/0 for the controller.
A fresh frozen unrestricted root passes2531/0, with499 inputs and successful
native harness execution, under
`verus\evidence\2026-11-30-bounded-finish-roundtrip\full-x64`.
The exact-pinned unrestricted replay also passes2531/0. A separate bounded-use-case
audit reconciles both roots, all499 source identities,2495 focused-control input
hashes and68 guarded native/quality records (60 nonempty test commands).
One equivalent control passes1/0; missing Finish, a one-byte-short wire budget
and lost decoded payload each reject0/1; lost encoder completion rejects1/1.
The first completion-control attempt also exhausted resources while looking
for additional diagnostics, so it was rejected as qualification evidence.
The final five controls use the same rlimit40 and mutations with first-failure
diagnostics (`--multiple-errors 0`). See `bounded-controls-final-x64` and
`bounded-use-case-audit.json` in that evidence directory.
The native boundary regression passes with normal/debug accounting and release
stored-path runs on both widths. Formal qualification here is **x64 only**.
The existing two-width full-audit baseline remains2514/0.

### Constructed bounded Finish roundtrip (November30)

The next client, `constructed_bounded_finish_roundtrip`, removes the supplied
valid encoder-State premise from the preceding use case. It constructs the
actual Window, hash-chain/head, Pending and SymBuf owners from canonical
capabilities, calls the production `State::from_allocated_storage` constructor,
and executes the actual tree/block initialization and scalar reset helpers.
Production `deflate::init` now uses that constructor; `zng_tr_init` and
`init_block` were moved unchanged into the verified State module.

The client constructs a local Stream, invokes the preceding bounded roundtrip,
and returns all five encoder backing capabilities as well as the encoded and
decoded buffers. It preserves the initialized Window, unchanged hash-table
contents, initialized symbol storage, exact decoded bytes/counters and untouched
I/O suffixes. The selected storage profile is a32768-byte half-window,
32768 previous-chain cells, the actual `HASH_SIZE` head array,65536 Pending
bytes and49152 symbol bytes. Input still ranges over every length0..65535.
Window/hash storage and input must be initialized; Pending/symbol storage need
not be. Sufficient capacities and explicit input/Window/output separation remain
entry obligations.

Returning the backing lenders requires more than pointer/capacity framing:
stream helpers now preserve the future of the nested mutable State reference.
Scoped borrowed owners avoid moving fields out of a State still borrowed by
`DeflateStream<'a>`. This uses existing checked permission/release machinery;
no new trusted primitive or verifier change is introduced.

This is local supplied-storage construction, not the complete public initializer.
Allocation metadata is merely preserved; it is not proved to describe these
buffers or the local State slot. Allocation partition/publication, complete
`reset`/`lm_init` (including hash clearing and level configuration), callback
binding, public teardown and broader profiles/streaming remain open.
Independent normative/trusted-model approval remains an external gate.

Development checks pass17/0 for the State helpers,7/0 for the foundational
stream helpers, and2/0 for the new connected client. Both frozen unrestricted
roots and both exact-pinned replays pass **2539/0**, with499 source inputs and
successful native harness execution. Seven focused controls per width pass:
equivalent1/0; four0/1 rejections for wrong level, omitted tree reset, omitted
window sizing and corrupted allocation metadata; and two1/1 rejections for
skipped input and swapped returned hash capabilities.

The scoped audit reconciles all four roots,6986 control-input hashes and68
guarded native/quality records, including60 nonempty test commands:
`verus\evidence\2026-11-30-constructed-finish-roundtrip\constructed-use-case-audit.json`.
The raw driver's expanded context initially exhausted rlimit40. Hiding the
completion predicate and explicitly supplying the direct-path trace witness
restored verification at the same budget without weakening any contract.
This new two-width **constructed-use-case audit** does not replace the2514
full-tranche control audit or establish the remaining whole-library obligations.

### Complete match reset/configuration (November30)

The constructed client now also executes the actual complete `lm_init`
sequence: window sizing, hash-head clearing, level configuration and match
position reset. The production wrapper delegates to the checked State method.
All ten scalar level profiles have exact checked table/lookup contracts in
`deflate\level_config.rs`; the function-pointer dispatch table retains its
original level-to-algorithm mapping separately. Dispatch and the surrounding
public API are not thereby verified. Rolling-hash selection is checked for
every `u16` chain limit, including the1024 boundary.

The roundtrip still accepts arbitrary initialized hash-head contents, but now
returns **zeroed** head contents rather than the unchanged contents of the
preceding2539 snapshot. Previous-chain contents remain unchanged. All five
backing capabilities, exact decoded bytes/counters, initialized Window/symbol
storage and unused I/O suffixes are still recovered. The proof uses the existing
head-storage shape lemma to reconnect the returned lender's length after
clearing; no new trusted primitive or candidate change is needed.

The State subtree focuses25/0 and the connected client2/0. Both unrestricted
roots and both exact-pinned replays pass **2546/0**, with500 source inputs,
runtime exit0 and unchanged rlimit40. Twelve focused controls per width pass:
one equivalent, nine0/1 semantic rejections and two1/1 semantic rejections.
They include omitted head clearing, omitted position reset, incorrect lazy
limits, an off-by-one rolling-hash threshold and a corrupted level-table entry.
The scoped audit reconciles12000 control-input hashes and68 guarded native/
quality records, including60 nonempty test commands:
`verus\evidence\2026-11-30-reset-configuration\reset-use-case-audit.json`.
The new native regression tunes and resets/reuses the raw encoder at every
compression level, checks cleared heads/restored settings, and compares the
repeated wire bytes and decoded payload. Debug-accounting encoder suites pass
201 on x64 and199 on x86.

The next reset obligation is `reset_keep`'s public accounting, wrap/status and
checksum-state setup. Complete allocation/publication, public initialization/
teardown, general LZ/streaming and independent model approval also remain open.
This is another scoped use-case qualification, not whole-library completion or
a replacement for the2514 full-tranche control audit.

### Encoder reset-keep accounting and wrapper setup (November30)

The production `reset_keep` now delegates to `reset_keep_with_crc`, whose body
checks the actual counter/message/data-type reset, Pending reset, wrap/status
normalization, checksum-field selection, last-flush sentinel and tree/cache
initialization. It preserves the input/output descriptors, search configuration,
match positions, Window/hash resources and nested State lender. Supported wrap
values are-2..2. Reset-keep does **not** clear match history; full match reset
remains a separate checked operation.

The native wrapper supplies a reference to a compile-time `Crc32Fold::new()`
value. The proof checks exact copying of the supplied opaque value for gzip,
and preservation of the old value otherwise. It does not establish CRC
construction, SIMD representation or checksum meaning. Checksum initial
constants and `Z_UNKNOWN` are shared native/proof declarations, not copied
verification constants. The raw roundtrip does not use checksum operations.

The constructed roundtrip now constructs State directly, performs the
production-used reset-keep sequence on its actual Stream, then performs full
match initialization before encoding and decoding. The preceding input,
capacity, backing recovery, head-zeroing and exact byte/count/frame guarantees
remain. Helper/client focus passes1/0 and2/0. `i8::abs` lacks a specification
in the candidate; an equivalent checked sign branch avoids adding an assumed
specification. Structural ReturnCode matching exposes the initialization branch.
No new trusted primitive or candidate change is added.

Both unrestricted roots and both exact-pinned replays pass **2550/0**, with501
inputs, runtime exit0 and rlimit40. Fourteen controls per width pass: one
equivalent, eight0/1 reset-helper rejections and five1/1 connected-client
rejections. They cover accounting, Pending reset, negative wraps, gzip status,
supplied CRC copying, Adler setup, last-flush, tree initialization, skipped reset/
match initialization, wrong level/input and swapped returned capabilities.
The scoped audit reconciles14028 control-input hashes and68 guarded native/
quality records, including60 nonempty test commands:
`verus\evidence\2026-11-30-encoder-reset-keep\reset-keep-use-case-audit.json`.
Native reset-keep retention checks cover raw, zlib and gzip; debug-accounting
encoder suites pass202 on x64 and200 on x86.

The next encoder ingress step is actual allocation geometry, partition and
typed publication/reclamation. Supplied opaque CRC construction/meaning,
public C-ABI ownership, other compression profiles, general streaming and
independent approval remain open. This scoped audit does not replace the2514
full-tranche control audit or establish whole-library verification.

### Encoder allocation and arena-backed roundtrip (development)

The native `init` and `copy` now share checked allocation geometry and pointer
partitioning. Geometry focus passes7/0 on each Windows width: State and all five
buffers are aligned, ordered and non-overlapping, every leading alignment gap
fits, and the total is bounded by `isize::MAX`. Native compile-time assertions
bind State size/alignment and the hash-position cell width.

The partition consumes one canonical raw capability and produces a typed
uninitialized State slot, Window/prev/head/Pending/symbol slice capabilities and
retained padding. Reclamation returns the exact original domain/provenance.
Actual initialization of Window/prev/head now uses a checked `MaybeUninit`
fill loop instead of an assumed zeroing primitive. The generic State-write
helper is checked and used by native initialization and copying. This module
focus passes6/0 on both widths without a candidate or trusted-primitive change.

`partitioned_bounded_finish_roundtrip` passes1/0 on both widths. Given a live
arena, valid State layout and explicit I/O separation, it partitions and
initializes storage, runs the constructed/reset raw level-zero roundtrip for
every input length0..65535 with sufficient capacity, and recovers the entire
arena including padding. Exact decoded bytes, counters and unused output/wire
suffixes are preserved. It no longer requires independently supplied,
preinitialized encoder buffers.

The State slot remains uninitialized in this connected client: the encoder
State still executes locally. A direct in-place State borrow followed by
readback was rejected by Rust's borrow checker because `DeflateStream` couples
its State-borrow and backing-storage lifetimes; inferring a local lifetime did
not resolve the subsequent mutable-borrow conflict. The unsuccessful attempts
are not evidence of verification or a native memory-safety bug. Enclosing typed
State publication/return, resource-aware copying, callback/C-ABI binding and
independent review remain open rather than being assumed.

Native encoder suites pass204 on x64 and202 on x86, including layout equivalence
and all64 leading alignment residues with exact region/padding canaries.
Strict native lint and formatting pass. Guarded unrestricted development roots
pass2564/0 on both widths with503 source inputs and runtime exit0. Ten frozen
controls per width pass: one equivalent and nine semantic rejections covering
layout overlap/slack, pointer placement, padding recovery, initialization,
State-slot writes, arena-entry range and roundtrip accounting.
Evidence: `verus\evidence\2026-11-30-encoder-arena-development`.
These are development results, not a new complete pin/control/native audit;
the latest scoped qualification remains2550/0.

The following contracted-allocation client focuses1/0 on both widths. It
reuses the explicit callable allocation/release contracts, with an additional
numeric freshness requirement separating each successful arena from input and
wire. Allocation failure preserves wire/output capabilities exactly and
returns `MemError` with zero counts. Success completes the bounded roundtrip
and invokes the supplied release callable with the original pointer, base,
size and authority. The opaque Stream allocator is not called or identified
with these callables. This does not establish physical C-callback behavior,
external deallocation effects or the in-place State/ABI theorem.
Fresh guarded development roots pass2565/0 on both widths with503 inputs,
runtime exit0 and rlimit40. Four focused controls per width pass (one
equivalent and three semantic rejections) for false allocation success,
incorrect release base and lost decoder consumption:
`verus\evidence\2026-11-30-encoder-contracted-allocation-development`.

### In-place encoder State view (development)

The lifetime constraint above is now resolved locally without weakening
ownership. `DeflateStreamView<'call, 'storage>` separates the call borrow from
backing storage; `DeflateStream<'a>` remains an alias with the original coupled
lifetime. The field order/types and existing public entry signatures are
unchanged. The same-source stored/reset helpers accept the separated view.

The arena-backed client now constructs an owned `State<'static>`, writes it
into the actual typed slot, borrows that slot for reset and the complete
bounded roundtrip, reads the completed State back, recovers all five buffer
capabilities and rejoins padding/State storage. Reclamation uses the completed
State's original allocation metadata. This client focuses2/0 on both widths;
the earlier local-State constructed client still focuses2/0 on x64.
Native encoder suites pass205 on x64 and203 on x86, including an in-place
roundtrip/readback/canary regression for lengths0,37,65535. Strict lint and
formatting pass. Fresh unrestricted roots and exact candidate-pin replays
qualify2566/0 on both widths, with503 source inputs, runtime exit0 and rlimit40.
The scoped audit reconciles64 focused controls (eight equivalents and56
semantic rejections),32192 control-input hashes and68 guarded native records,
including60 nonempty test commands. Controls cover in-place publication/
readback/reclamation, geometry/initialization, allocator outcomes/release and
reset/caller ownership. Evidence:
`verus\evidence\2026-11-30-encoder-in-place-development\in-place-use-case-audit.json`.
Despite the historical directory suffix, this is now a completed scoped audit;
it does not replace the2514 full-tranche audit or establish the whole plan.

This removes the specific scoped State-borrow/recovery obstacle. It does not
establish public C-header casts, call-entry/return loan transfer, actual callback
effects, resource-aware copying, all compression profiles or independent review.

### Public encoder entry selection (development)

The actual `deflate` entry validation and stored-profile selection now share
the checked `DeflateStreamView::classify_entry` implementation. It preserves
StreamError-before-BufError priority, rejects non-Finish calls after Finish,
and selects the raw stored controller only for the original profile. Its
contract frames the entire Stream/State and the nested State loan. The bounded
roundtrip proves that its supplied resources pass this exact entry selection.
Classifier and connected roundtrip each focus1/0 on both widths; native encoder
suites pass206/204, including error-priority and unchanged-buffer checks, with
strict lint/format passing. Guarded unrestricted development roots now pass
2567/0 on both widths with503 inputs, runtime exit0 and rlimit40. Six frozen
controls per width pass: one equivalent and five semantic rejections covering
null output, error priority, stored-level selection, wrong roundtrip flush and
missing header transition. Evidence:
`verus\evidence\2026-11-30-encoder-entry-isolated-development`.
The initial root attempts exhausted rlimit40 in `control_frame_header`;
isolating that existing proof with a spinoff prover fixed the regression without
changing its statement or increasing the limit. The scoped audit remains2566;
these new development receipts are not another full pinned/native audit.
This joins the actual branch predicates, not the C-header cast, callback effects,
error-message representation or all branches of the public function.

### Encoder copying and contracted arena recovery (development)

The actual encoder copy path now uses checked initialized copying for Window,
previous-chain and hash-head storage, together with the existing Pending and
symbol-buffer clones. The shared generic loop preserves source contents and
every destination cell outside its copied prefix; it adds no trusted memcpy.
Window copying explicitly requires completely initialized source storage.
The native State reconstruction now uses `clone_with_storage`: all remaining
scalar/tree fields and the three bit-cache fields are preserved, new owners and
allocation metadata are installed, and `gzhead` starts as `None`, as before.
An explicit three-field TreeDesc copy avoids relying on the derived Clone's
missing Verus specification. Existing debug-counter initialization is unchanged.

The kernel focuses2/0, each of the three owner clones and State reconstruction
focuses1/0 per width. Guarded roots qualify2574/0 on both widths. The subsequent
`partitioned_clone_reclaim` client copies all five owners into a fresh arena,
writes and reads the actual State slot, records the copied contents/metadata,
and recovers the complete destination domain/provenance, including padding.
Its focus passes1/0 per width and guarded roots qualify **2575/0**, with504 inputs,
runtime0 and rlimit40. Seventeen frozen controls per width pass (three
equivalents and fourteen semantic negatives):
`verus\evidence\2026-11-30-encoder-cloned-arena-development`.
The client currently covers a65536-byte Window,32768 previous-chain cells,
the real hash-head size,65536 Pending bytes and49152 symbol bytes. Its ghost
observation is a historical snapshot, not a surviving capability after reclaim.

The further `allocated_encoder_clone` client uses the existing explicit callable
allocation/release contracts: allocation failure returns MemError without a
copy observation; success guarantees exact copied observations and transfers
the recovered original arena and release authority to the release callable.
Numeric freshness is explicit. Focus passes1/0 per width; guarded roots qualify
**2576/0 on both widths**, with504 inputs, runtime0 and rlimit40. Four frozen
controls per width pass (one equivalent and three semantic negatives):
`verus\evidence\2026-11-30-encoder-allocated-copy-development`.
Native encoder suites pass208 x64/206 x86, including independent copy/resume at
levels0 and6 and source/destination canaries; strict lint/format pass.
Initial copy-control attempts are retained but rejected: a runner mode was
incorrectly nested, then its State selector used the standalone rather than
the frozen composed-root namespace. The corrected controls require actual
semantic results; neither diagnostic was treated as a negative proof.

These are development qualifications, not a replacement for the2566 scoped
audit or2514 full-tranche audit. They do not establish escaping public copied
State/C-header ownership, gzip-header aliasing, physical C callbacks/free
effects, general LZ/streaming correctness or independent trusted-model approval.

The subsequent geometry continuation removes the fixed-buffer restriction:
copy/reclamation and contracted allocation now use the source's actual
`w_size`/`lit_bufsize` with explicit owner-capacity and layout relations.
All valid source-owner geometries in the allocation bounds are covered; the
existing copied-content, State-field and complete-arena guarantees remain.
Each generalized client focuses1/0 on both widths. Fresh unrestricted roots
still report2576/0 (stronger contracts, not additional counted checks), with504
inputs, runtime0 and rlimit40. Four geometry controls per width pass, rejecting
hard-coded default Window/symbol sizes and an incorrect Pending capacity.
Native copy/resume covers ten combinations of levels0/6, minimum/maximum
Window sizes and memory levels1/8/9 on both widths; strict lint/format pass.
Evidence: `verus\evidence\2026-11-30-encoder-copy-geometry-development`.
This expands backing geometry, not the compression/streaming or C-ABI theorem.

The following retained-copy client returns a live capability for the actual
copied heap-State slot, all five owned buffers and the remaining padding.
A separate retirement function reads the State, records its exact value and
recovers the complete original arena. The existing copy/allocator clients now
compose these operations across function boundaries rather than reclaiming
within the constructor. Closed specifications keep the capability's fields
private. Module focus passes2/0 and the composed client1/0 per width; guarded
roots qualify **2578/0 on both widths**, with505 inputs, runtime0 and rlimit40.
Seven controls per width pass (two equivalents/five semantic negatives).
Evidence: `verus\evidence\2026-11-30-encoder-live-copy-registered-development`.
The initial roots omitted the new experiment from the frozen source inventory;
those rejected attempts remain under `2026-11-30-encoder-live-copy-development`.
This establishes typed copied-State ownership across calls, not a public C
header, I/O loan binding, gzip-header aliasing or physical callback effects.

The next retained-State reuse proof invokes the actual reset-keep and match
initialization through a scoped mutable borrow of that heap slot. An induction
then performs any `usize` number of these resets before retirement: zero calls
preserve the exact State; positive counts establish initial raw stored State.
Allocation identity, full arena recovery and Window/previous-chain contents
are preserved. Focus passes3/0 per width; guarded roots qualify2581/0 with505
inputs, runtime0 and rlimit40. Six controls per width pass (one equivalent,
five semantic negatives), including skipped loops and wrong State loans.
Native copied-State tests perform two reset/recompression cycles across ten
geometry/level combinations per width; strict lint/format pass.
Evidence: `verus\evidence\2026-11-30-encoder-live-copy-reset-development`.
This proves repeated internal State loans, not public I/O loan acquisition.

The copied-State functional continuation joins that reset to the actual bounded
raw encoder/decoder and subsequent retirement. Given a valid retained copy at
level0/wrap0, initialized input of length0..65535, explicit separated I/O
capabilities and at least `length + 5` bytes in each destination, it guarantees
`StreamEnd`, the original decoded bytes, exact counts, unchanged suffixes and
complete arena recovery. It does not assume prior encoding success.
Reset/roundtrip focus passes4/0 per width; guarded roots qualify2582/0 with505
inputs, runtime0 and rlimit40. Five controls per width pass (one equivalent and
four semantic negatives). Native encoder tests pass209 x64/207 x86, including
copied/reset exact-budget lengths0,1,65535 at minimum/maximum geometry;
strict lint/format pass. Evidence:
`verus\evidence\2026-11-30-encoder-live-copy-roundtrip-development`.
This is development qualification, not a new pinned/control/native audit:
the scoped audit remains2566/0 and full-tranche audit2514/0 on both widths.

The allocation-to-release copied-State client now qualifies2583/0 on both
widths (505 inputs, runtime0, rlimit40). It acquires through the explicit
allocator contract, creates the copy, resets and roundtrips it, recovers the
entire arena and passes the original release authority/base to the release
contract. Allocation failure returns `MemError`, untouched buffers and zero
counts; successful allocation guarantees the exact bounded roundtrip.
The source owners/layout and separated I/O remain explicit premises, but a
pre-existing destination State is no longer required. The strengthened copy
Window frame and composed client each focus1/0 per width. Six controls per
width pass (one equivalent, five semantic negatives); native copy tests pass
3 per width with strict lint/format. Evidence:
`verus\evidence\2026-11-30-encoder-allocated-copy-roundtrip-development`.
This does not bind the callable model to actual C callbacks or the public
copied stream header, and does not supersede the2566/2514 audits.

### Physical LZ Window reads (development)

`Window::read_word8` now connects eight initialized bytes at a checked Window
offset to their exact little-endian word using the existing shared permission
API. Actual longest-match quick-prefix loads use this helper. Focus passes1/0
per width; guarded roots qualify2584/0 (505 inputs, runtime0, rlimit40).
Four controls per width pass: one equivalent and three semantic rejections.
Native encoder tests pass210/208 in debug-accounting and211/209 in release;
the new regression covers all Window widths, unaligned offsets and the final
eight bytes. Strict lint/format pass. Evidence:
`verus\evidence\2026-11-30-encoder-window-word-development`.
This verifies the physical reader, not the longest-match caller's range
invariants, complete LZ search or SIMD comparison dispatch.

The shared range lender and remaining longest-match physical-read integration
now qualify2585/0 on both widths (505 inputs, runtime0, rlimit40). The actual
tail slice uses the checked lender, and the remaining eight-byte probes use
the word reader rather than raw array-pointer reads. Reader focus passes2/0;
six controls per width pass. Native encoder tests pass210/208 debug-accounting
and211/209 release with strict lint/format. Empty, end-of-allocation, full and
unaligned ranges are covered. Evidence:
`verus\evidence\2026-11-30-encoder-window-range-development`.
This still requires initialized in-range Window resources; the complete
longest-match caller/chain invariant and comparison backend remain open.

The next chain-counter transition qualifies2586/0 on both widths (505 inputs,
runtime0, rlimit40). It makes the existing release-mode wrapping subtraction
explicit, eliminating a reproduced overflow-checking panic for zero or
reduced-to-zero tuned counters. The checked continuation consumes one unit
of the conditional budget (zero represents65536 before the first decrement).
Focus passes1/0 and four controls per width pass. Native encoder tests pass
211/209 debug-accounting and212/210 release, including20 tuned roundtrips;
strict lint/format pass. Evidence:
`verus\evidence\2026-11-30-encoder-chain-budget-development`.
This fixes zlib-rs arithmetic, not a Verus blocker. It proves the counter
transition, not the whole search loop or a bound equal to the literal tuning
argument when that argument yields zero.

The probe-offset and physical prefix composition qualifies2589/0 on both
widths (505 inputs, runtime0, rlimit40). The native offset calculation proves
the maximum259-byte extent; `Window::match_prefix8` returns either complete
eight-byte equality or the exact first mismatch in initialized storage.
Focus passes1/0 and2/0 respectively, with eight controls per width, including
rejected offset underflow, shifted physical reads and false prefix results.
Native encoder tests pass211/209 debug-accounting and212/210 release with
strict lint/format. Evidence:
`verus\evidence\2026-11-30-encoder-lz-probe-development`.
This adds no trusted primitive and does not prove the enclosing search loop.
The scoped2566 and full-tranche2514 audits are unchanged.

The native paired end/start probe now qualifies2590/0 per width (505 inputs,
runtime0, rlimit40). `Window::probe_matches` proves the exact conjunction of
physical eight-byte equalities from one range bound and preserves end-first
short-circuit evaluation. Focus1/0 and five controls per width pass, including
rejection of an excessive offset, ignored mismatches and shifted candidates.
Native encoder suites pass212/210 debug-accounting and213/211 release, with
all four start/end mismatch combinations, aliasing and the allocation-end
boundary covered. Strict lint/format pass. Evidence:
`verus\evidence\2026-11-30-encoder-paired-probe-development`.
This composes the physical probes; establishing their preconditions throughout
the complete search remains open. The earlier audit boundaries are unchanged.

Actual masked chain traversal now qualifies2593/0 on both widths (505 inputs,
runtime0, rlimit40). `next_chain` joins the counter transition to an in-bounds
physical table read, the strict distance-limit decision and preservation of
the current position when the budget is exhausted. Focus3/0 and five controls
per width pass. Native encoder suites pass213/211 debug-accounting and214/212
release with strict lint/format. Evidence:
`verus\evidence\2026-11-30-encoder-chain-traversal-development`,
with accepted controls under `traversal-controls-final-{x64,x86}`.
Search-wide table coherence, history meaning and caller invariants remain open.

The actual paired-probe search loop now qualifies2596/0 on both widths
(505 inputs, runtime0, rlimit40). Under explicit initialized Window bounds
and nonincreasing chain entries, `Window::find_probe` terminates and refines
the finite first-match model exactly, including the final position/counter.
Search focus2/0 and model termination1/0 pass per width. Six controls each
pass, rejecting false results, shifted reads, premature limits, skipped
initial-zero budgets and a nondecreasing loop. Native encoder suites pass
214/212 debug-accounting and215/213 release with strict lint/format, including
budget/limit exhaustion, successful probes and a zero-budget self-cycle.
Evidence: `verus\evidence\2026-11-30-encoder-probe-search-development`.
This closes the extracted inner loop under its premises, not producer-supplied
chain coherence, the quick-prefix loop, outer lazy search or comparison ISA.

The reachable-chain refinement qualifies2598/0 on both widths (505 inputs,
runtime0, rlimit40). The search now requires order only for links followed
within its budget, not every masked table entry. Stale unused/sentinel cells
and an initial candidate at or below the distance limit are therefore allowed.
The native search body and exact result guarantee are unchanged. Focus passes
2/0 for search and1/0 each for the chain model and arbitrary-budget self-cycle
lemma per width. Eight controls per width pass; targeted native regression
passes1/0 per width in debug-accounting/release, with strict lint/format.
Evidence: `verus\evidence\2026-11-30-encoder-reachable-chain-development`,
accepted controls `reachable-controls-final-{x64,x86}`.
The actual State/hash producers must still establish the reachable predicate.

The native quick-prefix search now qualifies2602/0 on both widths (505 inputs,
runtime0, rlimit40). `Window::find_prefix` proves termination and exact first
accepted prefix, final candidate and counter, preserving the full-eight-byte
`Some(0)` sentinel and rejecting prefixes equal to the previous best. Loop
focus passes2/0 per width; the canonical prefix lemma and recursive model each
pass1/0 on x64 and are included in both unrestricted roots. Six semantic
controls per width pass. Native encoder suites pass215/213 debug-accounting
and216/214 release, with strict lint/format.
Evidence: `verus\evidence\2026-11-30-encoder-prefix-search-development`,
`prefix-controls-{x64,x86}`. Caller-established reachable ordering, the outer
LZ search/history theorem and ISA dispatch remain open. These are development
qualifications; scoped2566/full-tranche2514 audits remain unchanged.

Scalar-entry development qualifies2602/0 x64 and2603/0 x86 (505 inputs,
runtime0, rlimit40). The native x86 `compare256_slice` now uses checked
256-byte slice prefixes instead of raw array casts; its exact prefix contract
focuses1/0. The scalar kernel accepts exact-length slices and focuses2/0 per
width. Three kernel controls pass per width, plus four entry controls on x86.
Native encoder suites pass217/215 debug-accounting and218/216 release, with
strict lint/format. Non-x86 SIMD dispatch is unchanged and unproved.
Evidence: `verus\evidence\2026-11-30-encoder-scalar-entry-development`,
`scalar-controls-{x64,x86}`. No new trusted contract or verifier change;
the enclosing longest-match theorem and existing audit boundaries remain open.

Physical candidate-tail composition qualifies2603/0 x64 and2605/0 x86
(505 inputs, runtime0, rlimit40). The actual x86 `Window::match_length`
borrows both initialized tails and proves the exact 258-byte longest prefix
after two known-equal bytes. The x86 longest-match caller now uses this
checked helper; other architectures retain the original comparison path.
Helper focus1/0 x86 and prefix-extension lemma1/0 x64 pass, with both in
their applicable unrestricted roots. Two lemma controls pass on x64 and
eight lemma/helper controls on x86. Native encoder suites pass217/216
debug-accounting and218/217 release, with strict lint/format; overlap, alias,
allocation-end and first/last tail mismatches are covered.
Evidence: `verus\evidence\2026-11-30-encoder-physical-tail-development`,
`tail-controls-{x64,x86}`. Physical matching is not yet the complete
State-established chain/history theorem; scoped2566/full-tranche2514 stand.

Actual State search configuration qualifies2606/0 x64 and2608/0 x86
(505 inputs, runtime0, rlimit40). Native-used `w_mask`, `max_dist` and
`update_hash` now reside in the checked State source unit, each focusing1/0
per width. Contracts establish exact mask/reserved distance and both hash
branches under explicit geometry bounds. Seven controls per width pass.
Native encoder suites pass217/216 debug-accounting and218/217 release;
strict lint/format pass. Evidence:
`verus\evidence\2026-11-30-encoder-state-search-development`,
`state-controls-{x64,x86}`. This removes a source-assembly prerequisite,
not the enclosing search/chain/history obligation. Existing audit boundaries
remain unchanged.

The actual non-offset outer search qualifies2606/0 x64 and2613/0 x86
(505 inputs, runtime0, rlimit40). The x86 actual search module focuses4/0;
a constructed actual-State single-candidate client focuses1/0. Six x64
inner-prefix controls and eight x86 outer-search controls pass. Native encoder
suites pass218/217 debug-accounting and219/218 release with strict lint/format.
Evidence: `verus\evidence\2026-11-30-encoder-fast-search-development`.
The conditional theorem requires `SLOW=false`, initialized storage, explicit
State geometry and reachable-chain ordering. It proves termination and either
the unchanged prior pair or a lookahead-clipped physical match; it does not
reinterpret a previous-position lazy-search bound as a current-position match.
General chain producers, slow-offset search, logical history and codec/public
composition remain separate obligations. Scoped2566/full-tranche2514 audits
remain unchanged.

The distance/history continuation qualifies2607/0 x64 and2614/0 x86
(505 inputs, runtime0, rlimit40). The actual x86 wrapper and constructed client
pass4/0 and1/0, and the physical-window-to-logical-history lemma passes1/0.
It uses explicit legal
window geometry, a lower bound on the initial candidate and finite
window/input-prefix correspondence. For initial best at most two and returned
length at least three, it derives legal RFC distance and repeated-byte input
reconstruction, including overlap and clipped lookahead. Four x64 and eight
x86 semantic controls pass, rejecting wrong distances, missing correspondence,
unclipped history counts, missing geometry/initial limits and unjustified prior
match distances. Native218/217 debug-accounting and219/218 release, strict
lint/format pass. Evidence:
`verus\evidence\2026-11-30-encoder-fast-history-development`,
`history-controls-{x64,x86}`. This does not yet establish those entry premises
from arbitrary hash insertion/sliding or connect all token/codec callers.

The next producer-entry composition is in focused development. Actual
`StandardHashCalc::quick_insert_value` and `quick_insert_string` pass2/0 on
x64 with exact head/link updates and complete unrelated-State framing.
An x86 constructed-State client passes3/0, including two bit-vector obligations:
it clears heads through actual initialization, inserts window positions1 and2
through those methods and derives the non-offset search entry whenever the
returned head is nonzero. Any `u16` search budget is allowed; initial link
contents need not be zero. Equal four-byte input words establish that the
search branch is reached. The resulting match consumes the RFC-history
contract. Full roots pass2609/0 x64 and2619/0 x86 (505 inputs, runtime0,
rlimit40), with four x64/seven x86 focused controls under `hash-controls-v3-x64`
and `hash-controls-final-subset-x86`. Shifted-read, removed-head-guard and
direct history-distance/extent mutations hit resource limits and remain
unqualified; those failed attempts are preserved, not counted as negatives.
The accepted subset checks exact hash value/position, physical extent, cleared
heads, first insertion and rejection of an unestablished zero candidate.
This is a concrete producer sequence, not general wrapped/slid insertion
history or complete mutation coverage.

The actual State match-tally wrapper has now moved unchanged into the checked
State source. Focused State verification passes25/0 x64; an x86 constructed
hash/search-to-physical-match-record client passes1/0. Block initialization
exports zero-tail, empty-record and histogram/frequency facts already produced
by the actual initializer. Match tally preserves unrelated State, updates the
physical record and histograms, and composes RFC history with the token-prefix
model. The constructed token client assumes a two-byte preceding history;
it is not a complete compressed stream. Native218/217 debug-accounting and
219/218 release plus strict lint/format pass. Guarded development roots pass
2610/0 x64 and2621/0 x86 (505 inputs, runtime0, rlimit40). Five x64/eight x86
focused controls pass under
`verus\evidence\2026-11-30-encoder-state-match-tally-development`.

Actual State literal tally and its split-borrow helper now have checked
physical-record, histogram, ownership and history contracts. A constructed
client writes the first two Window bytes as literals before any usable match,
so its two or three physical records represent an input prefix from empty
history, without supplying preceding bytes. State focus27/0 x64 and client1/0
x86 pass. Guarded development roots pass2612/0 x64 and2624/0 x86 (505 inputs,
runtime0, rlimit40); native218/217 debug-accounting and219/218 release plus
strict lint/format pass. Four x64/eight x86 focused controls pass under
`literal-controls-v2-{x64,x86}`. The initial ambiguous-selector attempt remains
a rejected frontend result. Evidence:
`verus\evidence\2026-11-30-encoder-state-literal-tally-development`.
This is a represented-input-prefix theorem, not complete input consumption,
physical wire emission or the public encoder. The following constructed
fixed-wire client now focuses1/0 on x86: it calls the actual fixed-frame writer
and alignment methods, producing an octet-padded final fixed block whose
independent RFC payload semantics equal the represented input prefix from
empty history. The three-record bound derives at most13 output bytes from a
16-byte Pending capacity. Physical allocation identity and untouched output
suffix are preserved. The actual alignment wrapper's strengthened suffix
frame focuses1/0 x64. Native producer cases now feed the real emitted bytes
to the real inflater and check exact bytes and unused-output canaries;
218/217 debug-accounting and219/218 release plus strict lint/format pass.
Guarded roots pass2612/0 x64 and2625/0 x86 (505 inputs, runtime0, rlimit40).
Three x64/seven x86 focused controls pass under
`verus\evidence\2026-11-30-encoder-produced-fixed-wire-development`,
`wire-controls-{x64,x86}`, including wrong final flags, omitted alignment and
shifted represented-input prefixes.
This is not a proof of full input consumption, the public compression loop,
or execution of the actual inflater (the latter currently has native evidence
for these cases). Scoped2566/full-tranche2514 audits
are not superseded by these development roots.

The next actual standard batch and rolling quick/batch wrappers now focus5/0
on both widths, covering all five checked hash methods together. Their contracts reuse
the owned producers, preserve all non-hash State and allocation/ownership
metadata, and specify exact clipped standard insertion or complete rolling
insertion plus history and conditional past-position preservation. Native
219/218 debug-accounting and220/219 release, strict lint/format pass; the new
State regression covers duplicate positions, wrapped indices, zero counts,
large standard requests and physical end-of-window bounds. Guarded roots
qualify2615/0 x64 and2628/0 x86 (505 inputs, runtime0, rlimit40), with seven
focused controls per width under
`verus\evidence\2026-11-30-encoder-hash-batches-development`.
The controls reject skipped batch entries, absent count/extent budgets and
discarded rolling history.

The following finite unwrapped-chain continuation is development-qualified.
It inducts over actual standard-batch prefix semantics from cleared heads,
leaving unrelated initial links arbitrary. Every populated link at positions
1..511 points strictly backward; a separate checked induction derives search
chain readiness for arbitrary budgets, including zero's65536-step meaning.
Both lemma focuses pass3/0 x64. An actual batch/quick-insertion/search client
for any scan position1..511 focuses3/0 x86, with an explicit legal-distance
guard and RFC-history postcondition. Native220/219 debug-accounting and221/220
release, strict lint/format pass; cases retain a stale65535 value at link0
and exercise the exact maximum-distance boundary.
Guarded development roots pass2621/0 x64 and2637/0 x86 (505 inputs, runtime0,
rlimit40), with four x64/seven x86 frozen controls in `chain-controls-v4-*`.
They reject missing cleared heads, out-of-range links, nondecreasing recursion
and, on x86, skipped insertion, shifted quick insertion and a missing distance
guard. The initial resource-limited mutation and subsequent diagnostic-mismatch
attempts are preserved, not accepted as qualified controls.
Wrapped/slid chains,
rolling-chain induction and the enclosing public compression loop are still
outside this unwrapped512-entry profile.

The actual State quick/batch hash dispatch now resides unchanged in checked
`state.rs`, with variant-specific input extents and exact standard/rolling
effects. The base and stream State assemblies focus29/0 each on x64; both
constructed producer clients now call this dispatch and focus3/0 each on x86.
Native encoder suites pass220/219 debug-accounting and221/220 release.
Strict lint and formatting pass after making the obsolete hash-variant imports
test-only. Guarded roots qualify2623/0 x64 and2639/0 x86 (505 inputs, runtime0,
rlimit40), with seven dispatch controls per width under
`verus\evidence\2026-11-30-encoder-state-hash-dispatch-development`.
The controls reject wrong algorithm forwarding, discarded batch counts,
insufficient rolling extent and an overflowing standard count budget.
This joins hash-algorithm selection, not CPU-feature/ISA dispatch.

The next rolling-chain continuation focuses4/0 for batch-link induction on
x64 and3/0 for the combined actual State-dispatched producer/search client on
x86. It accepts either hash variant and arbitrary initial rolling history,
while retaining cleared heads, arbitrary stale unpopulated links and scan1..511.
The two standard/rolling chain regressions pass on both widths in debug and
release, with strict lint/format. Guarded roots qualify2627/0 x64 and2643/0 x86
(505 inputs, runtime0, rlimit40), with two/five frozen controls in
`verus\evidence\2026-11-30-encoder-rolling-chain-development\rolling-controls-v3-*`.
The first equivalent `history ^ 0` mutation needed an explicit bit-vector
identity; the arithmetic replacement initially lacked its required u32 cast.
Both failed attempts are retained, not counted as successful controls.
This is non-offset search with supplied State parameters, not the
level-nine slow-offset caller, wrapped/slid history or complete input encoding.

The following window-width generalization removes the512-entry restriction.
A shared checked bit-mask lemma covers512,1024,2048,4096,8192,16384,32768.
Both batch inductions now preserve the exact link-array length and prove
strict backward links through any scan before its first wrap. The mask,
standard, rolling and ordered-chain focuses pass3/0,1/0,2/0,1/0 on x64; the
actual dispatched producer/search client passes1/0 on x86. Native standard/
rolling cases cover all seven window sizes, arbitrary starting history,
stale link0 and each size's legal-distance boundary; both tests pass on both
widths in debug/release with strict lint/format. Guarded roots qualify2624/0
x64 and2638/0 x86 (505 inputs, runtime0, rlimit40), with six/eight frozen
controls under `verus\evidence\2026-11-30-encoder-window-widths-development`.
All505 current source hashes match each accepted snapshot, with the original
root binding checked separately. Lower query counts reflect factoring repeated mask
proofs, not less coverage. Wrapped/slid history remains open.

The next continuation permits masked-slot reuse before physical Window sliding.
Its `retained_links` predicate constrains only positions in the latest window,
not older positions whose slots have been overwritten. A checked distinct-slot
lemma and insertion preservation proof establish standard/rolling batch chains;
the legal-distance limit keeps search inside those retained positions.
Focuses pass3/0 index separation,1/0 insertion,1/0 standard,2/0 rolling and1/0
chain on x64, plus1/0 actual dispatched producer/search on x86. Native tests
add the first wrapped positions and final pre-slide scan for all seven widths;
both tests pass on x64/x86 in debug/release with strict lint/format.
Guarded roots qualify2628/0 x64 and2642/0 x86 (505 inputs, runtime0, rlimit40),
with six/eight frozen controls under
`verus\evidence\2026-11-30-encoder-wrapped-chain-development`.
The controls reject an aliased retained endpoint, self-pointing insertion,
missing cleared heads and nondecreasing recursion, plus omitted insertion and
missing distance guarding in the x86 producer. All505 current source hashes
match each accepted snapshot, with original-root binding checked.
Actual physical sliding,
slow-offset search and the enclosing complete-input loop remain open.

The December1 scalar hash-slide continuation now checks the actual State entry,
scalar dispatch and Rust wrapper3/0 on x86. Its contracts preserve exact
saturating head/link updates, all non-hash State, storage identity and ownership.
Scoped mutable-slice borrows with explicit ghost end values connect physical
updates back to the owned fields. Mask rebasing and retained-link preservation
focus3/0 and1/0 on x64; an actual x86 sliding client focuses1/0, preserving
recent links and head pastness after rebasing. Native sliding tests pass6/5
debug and7/6 release on x64/x86, with strict lint/format. Guarded development
roots qualify2632/0 x64 and2650/0 x86 (505 inputs, runtime0, rlimit40);
three/seven frozen-source controls pass. Evidence:
`verus\evidence\2026-12-01-encoder-scalar-hash-slide-development`.
The checked actual dispatch is x86-only;
x64 ISA dispatch, physical Window/cursor shifting and resumed insertion remain
separate obligations.

The following physical-slide join extracts the actual `fill_window` sequence
into `slide_match_window`, retaining Window-first/hash-second execution. The
actual module focuses4/0 on x86 with exact Window bytes/ownership, cursor and
match metadata, insertion clipping and wrapping block-start arithmetic. A pure
LZ-history rebasing lemma focuses1/0 x64; the actual retained-chain/LZ client
focuses1/0 x86. Full native encoder tests pass223/222 debug and224/223 release
on x64/x86, and both standard/rolling post-slide search regressions pass in all
four configurations. Strict lint/format pass. Guarded development roots
qualify2633/0 x64 and2653/0 x86 (505 inputs, runtime0, rlimit40), with four/nine
frozen-source controls passing under
`verus\evidence\2026-12-01-encoder-window-slide-development`.
This does not yet verify resumed insertion, the complete
`fill_window` loop, x64 ISA dispatch or public compression ownership.

The resumed-insertion continuation generalizes both standard and rolling batch
induction from cleared tables to arbitrary prior head pastness and retained
links at a positive insertion origin (joint focus3/0 x64). An actual State
batch client focuses1/0 x86; a composed physical-slide, resumed-batch, quick
insertion and non-offset search client focuses1/0 x86, exporting reconstruction
of each returned match from the unchanged original logical input. Native
standard/rolling tests compare resumed nonempty tables/history against an
independent insertion loop and reconstruct post-resumption matches, passing
on both widths in debug/release. Strict lint/format pass. Guarded development
roots qualify2636/0 x64 and2658/0 x86 (505 inputs, runtime0, rlimit40), with
four/ten frozen-source controls passing under
`verus\evidence\2026-12-01-encoder-resumed-chain-development`.
Complete input consumption and slow-offset search remain open.

The next slow-search prerequisite extracts the actual initial hash-head and
improved-match link-selection loops into native-used helpers. Exact recursive
selection contracts cover hash history, strict tie behavior, selected offsets,
early termination and bounds; joint focused checks pass9/0 x86 and the whole
checked match module passes13/0. A reusable recent-link-to-ordered-chain proof
passes3/0 x64, with the actual resumed State producer exporting its premise
(focus1/0 x86). Native encoder suites pass225/224 debug and226/225 release on
x64/x86, including independent reference selection tests; strict lint/format
pass. Guarded roots qualify2639/0 x64 and2670/0 x86 (505 inputs, runtime0,
rlimit40), with three/nine frozen-source controls passing. At that snapshot the enclosing
`longest_match_help` contract requires `!SLOW`: those helpers alone do not
prove full slow search, offset-dependent loop invariants or its caller entry.

The following full-search composition removes that exclusion by proving both
actual modes. The loop retains offset-dependent candidates/limits and recent
chains, with lexicographic decreases `(258 - best_len, chain_budget)` because
successful offset reselection can continue without spending chain budget.
The checked match module passes14/0 x86. Its slow wrapper exports RFC input
reconstruction for fresh matches, and the actual fresh-batch and physical-slide/
resumed producers accept either search mode (1/0 each x86). Initial/lazy fallback
and its lookahead clamp remain explicit outputs, not assumed valid new matches.
Native suites pass226/225 debug and227/226 release on x64/x86, including lazy
fallback, short lookahead, zero/max budgets and post-slide history tests;
strict lint/format pass. Guarded development roots qualify2639/0 x64 and
2671/0 x86 (505 inputs, runtime0, rlimit40), with three/nine frozen-source
controls passing under `verus\evidence\2026-12-01-encoder-slow-search-development`.
Outer lazy-token/cursor induction, complete input/flush profiles, x64 ISA
dispatch and public ownership remain separate.

The next cursor-history join strengthens the capped search relation to cover
all physical lookahead. Projection, advancement and physical-copy lemmas
focus3/0 x64; the native-used `State::advance_match_input` focuses1/0 x86
and replaces the slow algorithm's literal/deferred cursor updates. Encoder
suites remain226/225 debug and227/226 release on x64/x86, with strict lint/format.
The actual physical slide and advancement/slide/resumed-search composition
each focus1/0 x86, preserving full history and reconstructing fresh matches at
the advanced logical position. Explicit storage-value witnesses connect
sequence lengths to allocation capacity; no new entry assumptions or trust
were needed. Guarded development roots qualify2643/0 x64 and2676/0 x86
(505 inputs, runtime0, rlimit40), with four/nine frozen-source controls passing
under `verus\evidence\2026-12-01-encoder-full-history-development`.

The following refill join composes actual permissioned Window copying, input
settlement and lookahead extension with the full-history relation. Its pure
append lemma focuses1/0 x64 and its resource-backed client focuses1/0 on both
widths, including zero consumption, modular totals, source identity, ownership
and untouched destination bytes. The formerly isolated raw-copy/Window clients
are now included in the full stored-stream assembly. Guarded development roots
qualify2647/0 x64 and2680/0 x86 (507 inputs, runtime0, rlimit40), with six
frozen-source controls per target under
`verus\evidence\2026-12-01-encoder-refill-history-development`. Checksum wrappers
and enclosing `fill_window`/lazy-token induction are not supplied by this client.

The next lazy-token join extracts the actual previous-literal and
previous-match tally operations from the slow algorithm. Logical history is
at `position - 1`, not the current search position; byte equality for a carried
match remains an explicit premise rather than treating lazy fallback as a new
match. Two history lemmas focus2/0 x64 and both native-used State methods
focus2/0 x86, preserving token/histogram/owner frames. Native encoder suites
pass226/225 debug and227/226 release on x64/x86; a subsequently added
minimum/maximum-length deferred-token reconstruction regression passes per
width/profile, with strict lint/format. Guarded development roots qualify
2651/0 x64 and2684/0 x86 (507 inputs, runtime0, rlimit40), with four/nine
frozen-source controls under `verus\evidence\2026-12-01-encoder-lazy-token-development`.

The following search-to-token client composes either actual search mode,
one-byte deferral, previous-token emission and exact remaining consumption
(focus1/0 x86). It preserves full history, ownership, token-prefix progression
and productive consumption of1..258 bytes. Reparameterizing the tally contracts
by the emitted token's logical position makes their prefix trigger directly
match caller facts; both helpers recheck2/0. The explicit `use_match` choice
does not prove the outer lazy comparison/flush decision. Guarded development
roots qualify2651/0 x64 and2685/0 x86 (507 inputs, runtime0, rlimit40), with
four/eight frozen-source controls under
`verus\evidence\2026-12-01-encoder-searched-token-development`.

The next native-used `finish_previous_match` extracts the actual slow branch's
post-tally updates, preserving State operation order, clipped interior
insertion, cursor/lookahead accounting and pending-match reset. Its exact
standard/rolling insertion-prefix and full-history contract focuses1/0 x86.
The search-to-token client now calls it rather than only advancing a cursor
(1/0 x86). Native suites pass227/226 debug and228/227 release on x64/x86;
the deferred-token regression additionally covers clipped/unclipped insertion
and minimum/maximum match consumption. Strict lint/format pass. Guarded
development roots qualify2652/0 x64 and2686/0 x86 (507 inputs, runtime0,
rlimit40), with four/ten controls under
`verus\evidence\2026-12-01-encoder-lazy-consume-development`.

The next retained-frontier client focuses1/0 x86. Given current-position
insertion and lookahead at least4, actual clipped consumption preserves
backward links and head pastness at a frontier at most two positions behind
the cursor; with at least2 bytes remaining, the frontier equals the cursor.
This does not establish the premise for every short-tail/refill path.
Its guarded qualification is included in the following lazy-search snapshot;
general short-tail/refill establishment and flush/profile induction remain open.

The actual slow algorithm now uses `lazy_match` for conditional insertion,
previous-match capture, guarded fast/slow search and short-match filtering.
It derives search entry from checked recent-link insertion and head pastness,
rather than assuming an arbitrary future State is searchable. A returned
length>=3 that improves the carried length has matching current bytes;
fallbacks are not promoted to that theorem. The start-zero and <4-byte tail
branches are included. Shared recent-link proofs focus7/0 x64, retained
adapters14/0 x86 and the native helper1/0 x86. Native encoder suites pass
228/227 debug and229/228 release, with strict lint/format. Guarded development
roots qualify2655/0 x64 and2691/0 x86 (507 inputs, runtime0, rlimit40), with
three/fifteen frozen controls under
`verus\evidence\2026-12-01-encoder-lazy-search-development`.
The incoming retained/head-past invariant still needs the complete outer
short-tail/refill/flush induction.

The following native `defer_match_input` helper focuses1/0 on both widths, preserving
physical matching at the previous cursor after one-byte advancement. A
nonflushing step client also focuses1/0 with full lookahead: it checks the
actual lazy comparison, either previous-token emission, first deferral, positive
consumption, token/input identity, pending-match validity and retained chains.
The short-tail generalization now passes: recent links are required only when
insertion/search can run, not for uninserted tail positions. The step and a
terminating finite token-loop client focus3/0 x86, including zero-start,
empty input, all short tails and final pending-literal emission. Explicit
initialized-window padding and token capacity prevent refill/sliding/flush.
This is composition of native helpers, not verification of the enclosing
public slow-stream function. Guarded roots pass2656/0 x64 and2695/0 x86
(507 inputs, runtime0, rlimit40). All six x64 and thirteen x86 controls pass.
The original shifted-input diagnostic-expectation failure is retained; the
corrected rerun requires the actual loop-invariant failure. Evidence:
`verus\evidence\2026-12-01-encoder-lazy-loop-development`.
These edits postdate2655/2691.

The next constructed client now binds actual State allocation-storage
initialization, tree/match reset and level4..9 configuration to an arbitrary
prepared Window prefix. Together with the strengthened token-count induction
it focuses4/0 x86; actual fixed-frame serialization/alignment then focuses1/0.
The theorem produces a final fixed RFC block representing exactly that prefix
and preserves pending-buffer ownership and untouched suffix. It requires
`length + MIN_LOOKAHEAD <= window capacity`, `3*length + 9 <= symbol capacity`
and `4*(length + 1) + 16 <= pending capacity`, across all seven Window widths.
This is not an actual flush-scheduler, allocation-callback or public-API
theorem. Native fixed-frame roundtrip regression passes on both
widths in debug/release across levels4..9, all widths, empty/short/match-boundary
inputs and three data periods, with untouched output suffix. Guarded roots
pass2656/0 x64 and2697/0 x86 (507 inputs, runtime0, rlimit40) under
`verus\evidence\2026-12-01-encoder-lazy-wire-development`; dedicated controls
are being batched with the subsequent input/output composition.

The subsequent caller-input/output composition focuses7/0 x86 with the lazy
clients and loop. Actual input copying/accounting feeds initialized lazy
compression, fixed-frame emission/alignment and actual raw-output delivery.
The resulting RFC payload represents the original input capability's bytes;
the theorem includes zero-input behavior, complete input consumption, modular
input accounting, initialized output and an untouched output complement.
The expanded native regression passes both widths in debug/release, including
raw-output drain and pointer/count checks; strict lint/format pass.
Guarded roots pass2656/0 x64 and2699/0 x86 (507 inputs, runtime0, rlimit40)
in session `files\encoder-lazy-output-development` on C: because Q: has little
free space. All live bindings were checked before subsequent source edits.
All two x64 and thirteen x86 controls pass after correcting a
shifted-source mutation's expected diagnostic to the actual RFC-postcondition
failure. The original rejected attempt is retained.
This remains a bounded single-block native-helper composition, not the public
slow scheduler, external allocation lifecycle or formal decoder join.

The subsequent arena composition exports complete buffer-ownership and
allocation-metadata frames through the lazy clients (focus7/0 x86). Actual
partition/initialization, input0..16379, levels4..9, 32KiB Window, final fixed
wire, State-slot write/read and complete raw-arena recovery focus2/0 x86.
The existing contracted allocator/release interface then composes with that
client (focus1/0): allocation failure preserves output; success produces RFC
wire and calls release with the recovered range and original authority.
The native regression covers the exact16379 capacity boundary on both widths
in debug/release; strict lint/format pass. Guarded roots pass2656/0 x64 and2702/0
x86 with507 inputs, runtime0 and rlimit40 in session
`files\encoder-lazy-arena-development`; live bindings are checked. All two x64
and eight x86 controls pass after retaining and correcting a ghost integer/usize
mutation error and its expected reclamation diagnostic. Exact-candidate pins
pass at the same counts. The completed scoped audit reconciles5070 control-input
hashes and70 guarded native records, including62 nonempty test commands.
Its receipt is `lazy-arena-use-case-audit.json` in that evidence directory.
The release contract checks authority/range at the callback invocation, not
physical reclamation by an arbitrary C allocator. Public callback/header-loan
binding and independent contract review remain open.

Post-audit decoder-completion work now proves that an incomplete symbol has
fewer than15 buffered bits, and that a complete canonical source prefix cannot
be reported as insufficient input. The two shared lemmas focus2/0 on both
widths; actual symbol reading focuses2/0 and read/consume1/0. These guarantees
also pass through actual literal/distance readers (1/0 each) and owned
BitReader payload methods (4/0), without changing runtime behavior or adding
trust. All20 selected native payload tests pass on both widths in debug/release,
with strict lint/format. This is focused development after the scoped audit,
not yet complete payload/State-loop induction or a formal lazy-wire roundtrip.

The next focused extension now closes a **bounded fixed-payload decoder
composition**: actual owned-reader header/symbol/extra-bit operations and
physical Writer literal/overlapping-match output, with a finite loop and EOB
consumption. Its six obligations pass on both widths. The loop is explicitly
given the expected decoded length; this is not the public inflate scheduler.
An x86 client calls the bounded lazy arena encoder, loans its actual output
bytes to the reader, and proves decoded bytes equal the original input while
recovering the arena and preserving output suffixes (focus1/0). The scope
remains input0..16379, levels4..9 and a32KiB Window. All21 native payload tests
pass per width/profile, including the new completion regression. Unrestricted
roots now pass **2676/0 x64 and2723/0 x86**, with508 inputs and runtime0.
The source-guarded native matrix also passes all eight test commands and the
established lint/format checks. Exact-candidate replays pass at the same counts.
Initial composite record-corruption controls exceeded rlimit40 and are retained,
not counted as semantic evidence. Their literal, match-distance and extra-field
mutations reject at the actual native helper boundaries instead. Final controls
also reject skipped payload execution, omitted EOB, short header consumption,
omitted physical decoding and shifted input. The new scoped audit reconciles
all21 controls (seven equivalents/fourteen semantic rejections),10668 input
hashes, both roots/pins and ten native records at unchanged rlimit40.
Receipt: session `files\fixed-decoder-development\fixed-completion-use-case-audit.json`.
This does not replace the2514 full-tranche audit or establish public scheduling.

The following live continuation removes the decoder's runtime decoded-length
argument. Completion now branches on the actual decoded EOB mode using a
read-only reader-copy lookahead; non-EOB records still execute the actual
record decoder. A new RFC-record lemma excludes EOB as a record's first symbol.
Residual payload bits prove termination, while the RFC output exists only in
ghost specifications. The lemma focuses1/0 on both widths, the complete
decoder module6/0 on x64, and the changed loop/frame/physical join2/0,1/0,1/0
on x86. Native boundary regressions pass on both widths/debug+release with
established lint/format. New unrestricted508-input roots pass2677/0 x64
and2724/0 x86 at rlimit40 with runtime0. All ten source-guarded native records
also pass, as do both exact pins. Updated frozen controls pass11/14 cases. Their
input-boundary pair uses unchanged length versus one-byte-short input: a
wrapping-add-zero probe failed readability, so the older wrapping-add-one
rejection does not isolate shifted-pointer behavior. The new scoped audit
reconciles all25 controls (nine equivalents/sixteen semantic rejections),
12700 control-input hashes and all root/pin/native records. Receipt: session
`files\eob-decoder-development\eob-completion-use-case-audit.json`.
This is EOB-driven experimental helper composition, not the public State
scheduler or a replacement for the2514 full-tranche audit.

The next live continuation connects checked reset operations to the **actual
decoder State**. Public reset/configuration entry points now call native-used
State adapters whose contracts preserve writer ownership, work arrays, pending
payload fields, allocation metadata and the reset-keep Window/history/error
differences. Window clearing/configuration also preserve the ownership mode.
State module focus passes10/0 and reset helpers7/0 on both widths. All11
selected native reset tests pass per width/debug+release, with established
lint/format. Unrestricted508-input roots pass2680/0 x64 and2727/0 x86 with
runtime0 at rlimit40. All14 source-guarded native records pass (twelve nonempty
test commands plus lint/format). Both exact pins and six controls per width
pass; the scoped audit reconciles four equivalents/eight semantic rejections
and6096 control-input hashes. Receipt: session
`files\decoder-state-reset-development\state-reset-use-case-audit.json`.
This closes the native-used field-wiring proof boundary, not public
InflateStream/C ABI acquisition or general State scheduling. The EOB roundtrip
and2514 full-tranche audits remain distinct.

### Remaining work queue

The immediate agreed milestone is complete at the conditional scoped boundary;
its next gate is independent review of `verification-scoped-theorem.md`, not
automatic expansion to every work family below.

The stage table above is the current summary; historical "next" paragraphs
below are not a chronological work queue. In particular, cached-power CRC
generation, linked-table semantics and per-call wire-to-installed-header
composition already have qualifications. Do not reopen them solely because an
older paragraph calls them unfinished. Neither this documentary audit nor the
module/binding inventory establishes that all feasible verification is done.

| Work family | Current next obligation | Classification |
|---|---|---|
| Decoder reset/configuration | Bind qualified State adapters to public entry/ownership | Actual State adapters and exact outcomes/frames are scoped-audited at2680/0 x64,2727/0 x86 roots/pins, six controls per width and14 guarded native records. Public InflateStream/ABI ownership remains open |
| Dictionary extraction | Actual Window chronological copy, initialized output and untouched tail; native `get_dictionary` uses the helper without requiring preinitialized output | Qualified in1998/0 roots on both widths; public ingress and dictionary acceptance remain open |
| Decoder reader/State | Establish slice-constructor permissions, standard-I/O boundary and persistent nonempty State/Window/Writer entry/return invariants | Persistent reader, retained-input rewind, block/stored/wrapper parsers, positive wrapper chunk schedules, typed payload and dynamic-table adapters qualify2072/0 roots/pins with6 audited controls per width. Rewind readiness and table-to-payload composition are checked for resource-backed clients, not all State returns. Remaining non-callback joins actionable, full allocation ingress conditional |
| Decoder streaming | Connect the checked raw stored controller/schedules to public entry/return ownership; then extend to remaining modes | Raw stored cross-frame schedules and resource recycling are included in2514/0. Live218/0 composition adds initialized history, typed arena recovery, conditional allocator outcomes and metadata-preserving I/O retirement. Guarded development roots pass2530/0. General dispatch streaming remains open; the raw supplied-resource induction need not be redone |
| Wrapper policies | Independent review of the scoped theorem; later extend remaining modes/public ownership | Latest2690/2874 focused-delta scope adds optional Bad-state retry to arbitrary rejected two-byte headers, preserving counters, buffers and release resources while replacing the error message. The generic typed retry step is also checked. Prior final stored-member/supplied-lender schedules remain qualified. General retry induction, C-header acquisition/clearing, actual callback binding, cross-phase headers, raw message publication, general ingress, gzip, SIMD/CRC and ABI joins remain open |
| CRC/public checksum | Physical aligned-input correspondence, remaining target/backend and dispatch/C-ABI joins | Open; cached-power generator is not the next missing theorem |
| Encoder producers | Join actual slow-loop refill/flush decisions and public decoder scheduling | Latest scoped lazy audit:2677/0 x64,2724/0 x86 roots/pins,11/14 controls,ten guarded native records. Bounded x86 caller input0..16379 roundtrips through actual fixed decoder helpers until EOB, without a runtime decoded-length argument, preserving arena and output suffixes. Earlier2566 stored roundtrip and2514 full-tranche audit remain retained. General streaming, public ingress/ABI/header loans, checksum meaning and other profiles remain open |
| Encoder streaming | Bind raw level-zero controller resources to public ingress; later cover broader flush/configuration and LZ profiles | Raw NoFlush/Finish controller/history, decoder composition and productive finite resupply are checked under supplied capabilities through2514/0. Public acquisition and the general fair-supply theorem remain open |
| Allocator/API | Bind explicit callable contracts to the actual C ABI and public header ownership | Latest2690/2859 focused-delta integration connects contracted allocation/failure/release to an actual physical State slot, initialized Window, constructed stored-zlib member execution, canonical I/O recovery and complete arena reclamation using State-derived base/extent. The C-header acquisition/clearing, actual callback translation/binding and independent approval remain open; no public allocator theorem is claimed |
| Other public/platform paths | Nonempty Rust/C ingress, aliased `inflateBack`, remaining backends and platform joins | Bounded inflateBack configuration now qualifies2079/0 with7 audited controls per width, fixing the direct Rust invalid-width shift panic. Other paths remain open/unassessed individually, not automatically blocked by the allocator limitation |
| Assurance | Independent normative/trusted-model approval and final complete frozen-source qualification | External review gate; cannot be self-certified by another proof run |

The November25 encoder owner and sliding continuations are audited under
`verus\evidence\2026-11-25-encoder-window` and
`verus\evidence\2026-11-25-encoder-slide` (450 inputs). The subsequent
SymBuf initialization and literal-write snapshots are audited under
`verus\evidence\2026-11-25-symbol-owner` and
`verus\evidence\2026-11-25-symbol-writes` (451 inputs). Match tally
is audited at2108/0; strengthened clone roots/pins qualify2110/0 under
`verus\evidence\2026-11-26-symbol-clone`. Owned Huffman and RLE batching qualify
2114/0 and2117/0 under `verus\evidence\2026-11-26-owned-huffman` and
`verus\evidence\2026-11-26-owned-rle`, each with six controls per width.
The subsequent counter refinement has a separate2117/0 qualification and six
controls per width under `verus\evidence\2026-11-26-rle-counter`.
Native generic hash sliding now has focused3/0 proofs and unrestricted
2120/0 roots/pins on both widths, with26 guarded native checks and five
audited controls per width under `verus\evidence\2026-11-26-hash-slide`.
State hash-table ownership, the
target-feature wrappers and ISA dispatch remain separate open joins.
The actual `State.prev` field now has a typed canonical hash-chain owner.
Its owner and allocated slide/release client focus7/0 and2/0 on both widths;
full roots and exact pins qualify2129/0, with26 guarded native checks and six
audited controls per width under
`verus\evidence\2026-11-26-hash-chain`. Fixed head-array ownership and clearing
subsequently qualify2139/0 with6 controls per width and26 guarded native checks
under `verus\evidence\2026-11-26-hash-head`. The paired insertion adapter and
repeated-insertion client qualify2141/0 with6 controls per width; native hash
arithmetic and its conditional bounded-index client qualify2154/0 with5 controls
per width. Each tranche passes26 guarded native/quality checks.
The actual standard/rolling producers then qualify2158/0 and their physical
Window input readers2161/0, with5 controls and26 guarded native checks per
tranche. The input audit reconciles457 inputs and2285 control-input hashes
per width; the original failed diagnostic matcher is retained separately.
Both batch loops now prove their exact table/history recurrence and arbitrary
two-batch composition. The joint2171/0 roots/pins qualify with eight controls per
width,459 inputs/3672 control-input hashes per width and26 guarded native checks
under `verus\evidence\2026-11-26-hash-batches-final`. Local unfolding of opaque
recurrences resolves the earlier standard-only counter-control timeouts; those
unaccepted attempts remain recorded. The three-allocation batch/recovery client
qualifies2176/0 roots/pins and26 native checks with six audited controls per
width and2754 control-input hashes per width. Both loops and split clients
now also preserve zero-or-earlier positions; their allocated client derives
that invariant from initialized storage. This continuation qualifies2183/0
roots/pins, six controls per width and26 guarded native checks under
`verus\evidence\2026-11-26-hash-history`.
The following nonempty owned encoder Window supports return from allocation,
arbitrary finite write/resume calls and consuming recovery with the original
deallocation authority. Focused proofs pass15/0 for storage,14/0 for Window
and7/0 for clients on both widths. Initial2199/0 roots pass; strict Clippy
exposed the intentionally not-yet-wired native State entry points. Two scoped
non-test `expect(dead_code)` annotations record that boundary without changing
runtime behavior or relaxing the Clippy command. Corrected roots and exact pins
qualify2199/0, with seven audited controls and3213 control-input hashes per width,
459 inputs and26 guarded native checks under
`verus\evidence\2026-11-26-persistent-encoder-window-corrected`.
The next continuation consolidates borrowed and owned storage in the existing
production Window constructor, removing the duplicate owned constructor.
HashHead/HashChain now carry the same optional-future ownership model, and
insertion/batch contracts preserve its ownership kind. An allocated table
factory and arbitrary finite request-schedule client return/resume the real
owners, compose exact batch prefixes and recover all three allocation tokens.
All affected owner/insertion/batch module focuses and the78/0 ownership-client
focus pass on both widths, as do the native lifecycle regressions. Unrestricted
roots/pins qualify2208/0 with nine audited controls per width,459 inputs,
4131 control-input hashes per width and26 guarded native checks under
`verus\evidence\2026-11-26-persistent-tables-corrected`.
This remains a separate-allocation storage witness, not native State publication
or combined-allocation teardown.
The decoder Window continuation now applies the same canonical representation
to its existing constructor, clone, empty/take and consuming recovery paths.
Its checked generic recovery helper explicitly settles borrowed futures rather
than treating transfer as an implicit frame. Allocated return/resume/clone/free
clients preserve chronological history and padding for arbitrary finite chunk
lists. Both-width storage/Window/client focuses pass16/0,21/0 and87/0; native
regressions and strict lint pass. The original2218/0 roots/pins under
`verus\evidence\2026-11-26-persistent-decoder-window` remain unaccepted because
native C API compilation exposed narrowed public constructor visibility.
The corrected solution restores native public APIs and exposes their ghost
contract model; both-width C API tests pass. Fresh roots/pins qualify2218/0 with
eight audited controls per width,3672 reconciled control-input hashes per width
and26 guarded native checks under
`verus\evidence\2026-11-26-persistent-decoder-window-corrected`. This advances persistent
decoder storage, not the combined State, callback or whole-stream theorem.
The following SymBuf continuation now carries persistent owned canonical storage
through its actual initialization, tally and batch methods. Returned-owner
literal schedules prove exact records and histograms, with independent cloning
and matched recovery/free. Owner/client focuses pass13/0 and93/0 on both widths,
and native regressions plus strict lint pass. Unrestricted roots/pins pass2225/0
with26 guarded native checks under `verus\evidence\2026-11-26-persistent-symbols`;
eight-control suites per width are audited, with3672 reconciled control-input
hashes per width. The pending-output owner is the next encoder storage join.
That owner now carries canonical permissions through construction, initialized
reads, reset/advance/rewind/extend, cloning and consuming recovery. Allocated
finite queue schedules and a borrowed-release client focus-check alongside the
actual owner (100/0 clients and11/0 owner per width). Six Pending native tests
per width, all169 x64 encoder tests and strict lint pass. Both unrestricted roots
under `verus\evidence\2026-11-26-pending-owner` hit resource limit40 in
`dynamic_stream::emit`; pins, guarded native checks and nine controls have not run.
Opaque sequence representations resolve that proof-resource failure at the same
limit; corrected roots/pins pass2243/0 per width under
`verus\evidence\2026-11-26-pending-owner-corrected`. All26 guarded native checks
and nine controls per width pass; the audit reconciles460 inputs and4140
control-input hashes per width. The following bit-serializer join now checks
actual send/flush/align with canonical storage, exact queued bits, zero padding
and outside-write frames (owner14/0 and finite-schedule client2/0 per width).
Seven Pending native tests per width and strict lint pass. Unrestricted roots
and exact pins pass2248/0 per width with26 guarded native checks under
`verus\evidence\2026-11-26-pending-bits`; all eight controls per width pass and
the audit reconciles460 inputs and3680 control-input hashes per width.
Header/payload/frame emitters and BitWriter/State still need ownership joins.
The following actual BitWriter constructor/send/flush/align/recovery core now
passes2261/0 unrestricted roots/pins on both widths and28 guarded native checks,
including debug-feature encoder tests. Persistent allocated schedules and borrowed
lender recovery are included; all nine controls per width and the audit pass under
`verus\evidence\2026-11-26-bit-writer-owner` (461 inputs/4149 control-input hashes).
Remaining BitWriter frame/tree methods,
State and debug-counter arithmetic in formal builds are outside this core tranche.
The actual stored-frame Pending owner and allocated Window-to-output client
now pass2263/0 unrestricted roots/pins on both widths and28 guarded native checks
under `verus\evidence\2026-11-26-stored-frame-owner`; all eight controls per width
and the audit pass. Wire-contract removal rejects both the changed existential
witness and the downstream wire assertion; both diagnostics are required.
The following fixed-frame owner joins actual `huff_batch` symbol production to
owned output and the original-input payload witness. Owner/client focuses and
nine Pending native tests per width pass; roots/pins pass2265/0 on both widths
and all28 guarded native checks pass under `verus\evidence\2026-11-26-fixed-frame-owner`.
All eight controls per width and the fixed-frame audit pass.
The actual dynamic-frame adapter and consuming persistent-symbol client now
pass focused checks. The client's supplied-table readiness, token/input relation
and schedule-space premises remain explicit; native State/tree construction is
not thereby joined. Unrestricted roots/pins pass2267/0 on both widths and28
guarded native checks pass under `verus\evidence\2026-11-26-dynamic-frame-owner`;
the original ownership-removal control finds the intended failure but exhausts
rlimit40. First-error reporting succeeds in focus but not in full-root replay.
An unrestricted x86 probe rejects the unchanged mutation at2266/1 without
exhaustion using rlimit120. The final budget120 suites now pass eight controls
per width, and the2267/0 audit reconciles461 inputs and3688 control-input hashes
per width. Missing ownership and wire use their calibrated120 budgets with
first-error reporting; other cases retain40. Failed suite versions are preserved.
The following actual BitWriter code,
tag, EOB/final-alignment and empty-block composition focuses18/0 with an allocated
schedule1/0 per width. Unrestricted roots/pins pass2278/0 on both widths with28
guarded native checks under `verus\evidence\2026-11-26-bit-writer-codes`;
all eight controls and the audit now pass, reconciling461 inputs and3688
control-input hashes per width. Actual fixed/dynamic BitWriter wrappers now
preserve the complete Pending ownership and wire witnesses. Their module
focuses20/0 and the two allocated clients each focus1/0 per width; native173/171
and strict lint/format pass. Their separate roots/pins pass2280/0 per width
with28 guarded native checks under `verus\evidence\2026-11-26-bit-writer-frames`;
all eight reviewed controls per width and the audit pass, with the same
461-input/3688-control-hash reconciliation.
The stored-block State helper now uses a canonical BitWriter stored-frame
method too. Its module/client focus21/0 and1/0 per width; native173/171 and
strict lint/format pass. Its separate roots/pins pass2281/0 per width with28
guarded native checks under `verus\evidence\2026-11-26-bit-writer-stored`;
controls and audit are pending. Enclosing State entry invariants and stream
induction remain open.
The actual scalar/selection dispatch probe focuses2/0 on x86, but its AVX2
wrapper is rejected on x64 because Verus does not support the unsafe
`force_target_feature` attribute. Frozen boundary probes are retained under
`verus\evidence\2026-11-26-hash-dispatch-boundary`; their source edits were
removed without adding assumptions or suppressing target features.
The enclosing State allocation/publication/clone/teardown is still open.
Focused development uses `cargo verus focus`; final roots, pins, mutation
controls and source-guarded native checks remain separate evidence gates.
These tranches do not close the persistent allocation/State or full-stream theorem.

The next encoder composition is the actual algorithm loop, not another claim
about the already-checked token kernels. `algorithm\huff.rs` and
`algorithm\rle.rs` call the owner adapters between `fill_window` and
`flush_block!`. Entry and resume must establish the same canonical Window and
SymBuf permissions plus cursor, zero-tail and frequency invariants. The joins
still need `read_buf_window`/raw input provenance, hash-chain updates during
refill and `zng_tr_flush_block`/pending output ownership. The complete effects
of `State::init_block`, including `matches = 0`, now compose in the actual
`initialize_state_block` owner method. Owner and allocated recovery client each
focus1/0 per width; native173/171 and lint/format pass. Initial unrestricted
roots fail an existing zlib-header consumer's implicit concatenation argument.
An explicit proved input-suffix/cache-prefix bridge restores its focused check
on both widths; corrected roots/pins pass2282/0 per width with28 guarded native
checks under
`verus\evidence\2026-11-26-state-block-reset\qualified-{x64,x86}`.
All six controls and the audit pass per width, reconciling461 inputs and2766
control-input hashes. Separate resource-limited serializer controls remain open.
The actual Pending-to-output copy now uses
`copy_into` over potentially uninitialized output, with exact prefix and
untouched-suffix contracts; owner and allocated copy/drain/free client each
focus1/0 per width. Native174/172 and four strict output-frame modes pass;
roots/pins pass2284/0 per width with28 guarded native checks under
`verus\evidence\2026-11-26-pending-output`. Its corrected C control-flow receipt
uses `native-control-flow-corrected`; all eight reviewed unrestricted controls
per width and the audit now pass, reconciling461 inputs and3688 control-input
hashes per width.
Actual post-copy accounting/drain composition is now in development, retaining
the native debug-overflow ordering and release wrapping behavior. Owner and
allocated handoff each focus1/0 per width; roots/pins pass2285/0 per width with30
guarded native checks under `verus\evidence\2026-11-27-pending-output-accounting`.
All nine focused and unrestricted controls per width pass; the2285/0 audit
reconciles461 inputs and4149 control-input hashes per width.
The actual raw slice/copy/account/drain continuation now requires a canonical
mutable output capability and proves exact written cells and untouched guards.
Owner and independent source/output allocation-recovery client each focus1/0
per width; four native canary/overflow-order modes and format/lint pass.
Original and query-isolated raw-output roots/pins pass2287/0 per width with30
guarded native records. All8 raw-output controls per width and the cross-width
audit pass under `verus\evidence\2026-11-27-pending-raw-output-isolated`,
reconciling461 inputs and3688 control-input hashes per width.
The actual outer cache/length/zero-return/copy/account/drain composition now
uses `BitWriter::flush_to_raw_output`. Its method and allocated/recovery client
each focus1/0 per width, including exact bitstream conservation and null
zero-output. Native encoder176/174, both release boundary regressions, format
and strict lint pass. Frozen qualification of this composition is running under
`verus\evidence\2026-11-27-bit-writer-output`: roots/pins2289/0 and all32 guarded
native records pass; all nine controls per width and the audit pass, reconciling461
inputs and4149 control-input hashes per width.
A following bounded repeated-output client proves cumulative prefix/remaining
bitstream conservation, counter/cursor accounting and allocation recovery over
up to4096 offers. It focuses2/0 per width; native schedule/boundary tests pass
in both debug/release targets. Roots/pins pass2291/0 per width and all34 guarded
native records pass under `verus\evidence\2026-11-27-bit-writer-output-schedules`.
All eight focused and unrestricted controls per width and the2291/0 audit pass,
reconciling461 inputs and3688 control-input hashes per width.
The next client removes the4096-offer bound and proves exact minimum-of-supply
progress, focusing2/0 per width. Its2292/0 roots/pins,34 guarded native records,
ten controls per width and cross-width audit now pass, with461 inputs and4610
control-input hashes per width. It still bounds the initial queue and does not
establish complete encoder streaming.
The raw-input copy probe confirms unsupported `core::ptr::copy_nonoverlapping`
on both widths despite explicit capabilities; evidence is under
`verus\evidence\2026-11-27-raw-input-copy-boundary`. No new trust or input-slice
replacement was introduced.
The independent actual post-copy/post-checksum settlement now proves raw pointer
provenance/modular address, wrapping total and availability/zero-input effects
without granting memory access. Module/client focus3/0 and1/0 per width,
native178/176, release regressions and quality checks pass. Its initial roots
and exact pins pass2294/0 per width, all36 guarded native records and six focused
controls pass; full-control qualification and audit remain pending under
`verus\evidence\2026-11-27-input-accounting`.
External C capability acquisition, derivation of nonoverflow premises and
enclosing State entry/return invariants remain open.
The reset's canonical owner/tree-capacity premises still need to follow from
State entry. A bounded allocated Window/SymBuf client does not discharge these
State/refill/flush obligations.

Reset and dictionary extraction qualify together at1998/0 on both Windows
widths on the unchanged experimental Verus candidate, with442 inputs and25
audited controls per width. Native checks pass149 inflater,16 allocator and11
selected C API tests per width. They do not establish complete State ownership,
the unsafe public-buffer ingress contract, dictionary acceptance or wrapper
stream induction. Further source-level feasibility investigation remains work,
not evidence that the whole-library theorem is impossible.

The subsequent physical reader-input snapshot qualifies2003/0 on both widths,
with443 inputs, the unchanged sixteen-file candidate pin, ten audited controls
per target and18 guarded native/quality records. Its `audit.json` is retained at
`verus\evidence\2026-11-25-reader-input`. Later gzip Name/Comment prefix work is
qualified separately at2010/0, with444 inputs and7 audited controls per width.
Its20 guarded native/quality records include the five gzip tests per width.
The subsequent bounded physical header-storage implementation has2015/0
full/pinned roots,446 inputs,9 audited controls per width and20 native/quality
records. The persistent-reader successor qualifies2037/0 roots/pins,447 inputs,
9 audited controls per width and20 guarded native/quality records at
`verus\evidence\2026-11-25-reader-owner\audit.json`. It proves selected native
methods and arbitrary-length permission-backed byte scans, including valid
32-bit primed state. The wide-refill/advance successor qualifies2041/0 full
roots/pins,447 inputs,7 audited controls per width and20 guarded native/quality
records at `verus\evidence\2026-11-25-reader-cursor\audit.json`.
Neither snapshot establishes the
unchecked native slice constructor, unused-byte rewind, remaining raw reader
paths, full reader/State induction or public header ownership.

The retained-input successor qualifies2048/0 unrestricted roots and exact pins
on both widths, with9 audited controls per target and20 guarded native/quality
records at `verus\evidence\2026-11-25-reader-retained\audit.json`.
Original-range initialization and exact consumed-byte/cache correspondence now
support the actual rewind, sync-drain and byte-read methods. A repeated-refill
client establishes rewind readiness with fewer than eight initial primed bits;
chunked byte reads preserve the untouched output suffix. This closes the local
rewind prerequisite, not its establishment by all State/public-call paths.

The owned-parser successor qualifies2054/0 unrestricted roots and exact pins
on both widths, with9 audited controls per target and20 guarded native/quality
records at `verus\evidence\2026-11-25-reader-parsers\audit.json`.
Block/stored headers and zlib/gzip wrapper words now establish input ownership,
exact outcomes and partial state through the persistent reader. The remaining
reader metadata/payload adapters, slice construction and actual State induction
are still actionable at that snapshot; this is not whole-library verification.

The following positive chunk-schedule clients qualify2058/0 with7 audited
controls per width; the typed payload-reader successor qualifies2065/0 with9
audited controls,448 inputs and20 guarded native/quality records. It uses the
actual shared `ReturnCode` and checks exact input consumption, suspension,
metadata and strict distance outcomes. See the `reader-chunks` and
`reader-payload` audit records under `verus\evidence\2026-11-25-*`.
The subsequent zlib-header and dynamic-table readers qualify2070/0 and2072/0
roots/pins respectively, each with6 audited controls per width and20 guarded
native/quality records. The dynamic-table owner exports the wire transition
and payload-table readiness to an actual literal-reader client. This closes
those local reader adapters, not native slice ingress or State induction.

### Current allocator/API ownership limitations

The limitations below prevent closure or production promotion of the complete
allocator/API theorem. They do not prevent verification of supported native
helpers or conditional clients with explicit allocator contracts. The
standalone conditional results and assumptions are recorded separately above.

The typed-stream member audit does not close raw error-message publication.
The pinned candidate's existing `[T]::as_ptr` specification provides only
non-nullness and alignment, explicitly not contents, allocation permission or
stable identity (`source\vstd\std_specs\slice.rs:20-25` in the candidate checkout).
The standard `str::as_bytes` contract relates byte values to UTF-8 but does not
bridge them to that raw pointer. A source-read review therefore cannot promote
the framed message pointer to a permissioned C-string theorem. This is a
limitation of the current proof interface, not evidence of a zlib-rs defect.
No stronger trusted pointer specification has been introduced.

The November24 empty-owner join does not remove this production blocker.
Its shape contract gives no memory permission; a checked empty raw resource
can authorize only an empty range. Actual `State::new` and the decoding-loop
temporary owners can use this leaf result only after their surrounding
invariants and permission lifetimes are connected. `inflate::init` also needs
allocation-callback ownership, disjoint State/Window partitioning and retention
of the resource needed for whole-allocation deallocation. Independent review
of the candidate's trusted contracts is still mandatory; neither test counts
nor further candidate proof checks substitute for that review.

The continuation after1882 qualification tests the actual primitive boundary
used by WeakSliceMut/Writer/BitReader. Both raw-slice constructors and direct
raw-pointer dereferencing are unsupported by the pinned verifier. The official
permissioned fixed-array alternative verifies1/0 and rejects the wrong-pointer
control, but `PointsTo<[u8]>` is rejected by its `Sized` bound. Do not equate
this fixed-array capability result with ownership of arbitrary C API buffers.
Reproducible probes and classification are retained under
`verus\evidence\2026-11-21-ownership-capability`; see `verification-results.md`.

The raw-to-borrow bridge needs supported dynamic ownership semantics or a
reviewed memory-interface redesign. Project-local trusted wrappers, new
`assume_specification` declarations, and stronger allocation-size assumptions
are not substitutes for that proof. This is a concrete blocker for the current
whole-library proof path, not a reason to mark other open obligations complete.
No production source or accepted proof contract was changed by these probes.

The November22 local Verus candidate adds dynamic slice permissions and passes
its API regressions on both Windows widths. It is an **experimental trusted
extension**, not closure of this blocker under the production no-new-trust
rule. The initial focused caller passed3/0, but unrestricted checks exposed a
length-table assertion and missing `Iterator::count` trait specification.
Both are now resolved locally: a checked inductive length-table proof and a
bounded iterator-count contract permit unrestricted full-root plus consumer
acceptance1888/0 on both widths, with native execution and `--no-cheating`.
The recorded solver budget is40; default10 exhausted one existing encoder
proof. Selected controls accept an equivalent range condition and reject
incorrect length-table/count results semantically on both targets.

The original production pin and historical1882 qualification remain unchanged.
An experimental `-CandidatePin` replay checks exact source/tool/solver identities;
it is not production promotion. See `verification-results.md`,
`verus\evidence\2026-11-22-permissioned-slices` (initial failures) and
`verus\evidence\2026-11-22-local-blocker-fixes` (resolved blockers and full-root
results). Next establish actual allocation/C-buffer permissions, lifetimes and
State/Writer/Window entry invariants. Independent review of the proposed trusted
memory and count specifications is required before accepting the new trusted
boundary; full stream/API/platform joins and final assurance remain open.

### November23 actual Writer continuation

The extracted native-used Writer constructors, prefix borrow, literal push
and stored-copy methods now carry a lifetime-bound mutable slice permission.
A concrete allocation/copy/resumption/deallocation caller establishes the
release frame rather than assuming it. Unrestricted experimental roots
pass1908/0 on both widths; each has one equivalent control, three intended
semantic rejections and two borrow/lifetime rejections. Native inflater tests
pass128 on each width. Evidence and434-input/2604-control-hash audits are in
`verus\evidence\2026-11-23-writer-owner`.

The focused-cache integrity defect discovered during this work is repaired
locally and has a failing-before/passing-after Cargo regression. Use fresh
cache directories when adopting that driver; the focused harness includes
selector/driver/solver identities and supports function-level focus.
Neither the cache repair nor the Writer tranche proves public C-buffer ingress,
the other Writer operations, Window/State ownership, complete stream induction,
all backends or the new trusted primitives' soundness. Those remain open.

The unpadded `Writer::copy_match_back` continuation now verifies exact RFC
repetition and the recovered permission's untouched tail. Its unrestricted
experimental root passes1912/0 on both widths, with129 native inflater tests
per width. Each target's eight controls pass (one equivalent, five semantic
rejections and two borrowing rejections);434 source inputs and3472 control
hashes reconcile. Records are under
`verus\evidence\2026-11-23-writer-match-owner`.
The next owner composition must distinguish ordinary allocated Window storage
from `inflateBack`, where output and Window storage alias. Do not construct
independent exclusive permissions for those overlapping views.
`Window::extend` also joins checksum folding and dispatch; the current Writer
proof does not discharge those obligations or the enclosing C callbacks.

### November23 actual Window continuation

The actual Window constructor, prefix borrow, metadata queries, clear and
checksum-free append carry a borrowed dynamic permission. Append proves the
retained chronological suffix and unchanged padding under explicit initialized
storage and circular-metadata premises. An allocated two-chunk caller recovers
the complete permission. The1923/0 roots pass on both widths; seven controls
per target pass with436 inputs and3052 control-input hashes reconciled.
Records are under `verus\evidence\2026-11-23-window-owner`.

The following actual pointer-getter and consuming-release join passes1926/0
on both widths, with native execution and130 native inflater tests per width.
The caller deallocates using the pointer and extent returned by
`Window::into_raw_parts`. Five controls per target pass (one equivalent,
three semantic failures and one borrowing rejection);436 inputs and2180 control
hashes reconcile under `verus\evidence\2026-11-23-window-release`.
The subsequent `set_have` proof checks the initialized-prefix premise and
preserves storage/cursor/release identity; its15/0 owner and1/0 caller focus
checks pass. Unrestricted1928/0 roots and four controls per target qualify,
with436 inputs and1744 control hashes reconciled. The initialization premise
cannot be removed without a proof failure. Records are under
`verus\evidence\2026-11-23-window-set-have`.

Neither join establishes checksum-folding dispatch, cloning, empty-owner
permissions, C-buffer ingress or the aliased `inflateBack` relationship.
The `Writer::next_out` capability probe rejected raw `wrapping_add`; the initial
diagnostic is retained under the Window-release evidence. A subsequent isolated
vstd candidate adds explicitly recorded trusted contracts for mutable/constant
pointer advance, with modular addresses, element scaling and unchanged
provenance, but no memory-access permission. Native-used `next_out` and its
allocated caller pass2/0 focus checks each; initial unrestricted roots reach
1930/0 on both widths. Final pin/control qualification is ongoing under
`verus\evidence\2026-11-23-pointer-cursor-final`. This expands the proposed
trusted boundary and requires independent review; it is not production
promotion or a silent downstream assumption.

### November21 continuation status

The wrapper-reader tranche qualifies1876/0 with378 production bindings,
756 required proof identities,411 inputs and38 selected controls. It connects
the actual32-bit refill, dictionary-ID decode and gzip length reader to
independent wire interpretation, retaining exact exhaustion/error/reset frames.
Its evidence audit reconciles15618 case-input hashes and456 unchanged proof
hashes across four paired controls; records are retained under
`verus\evidence\2026-11-21-wrapper-readers-*`.

The native-width output counter continuation proves explicit wrapping,
append induction and low32-bit projection for gzip ISIZE. A valid zlib stream
exposed the pre-existing checked trailer-path addition on Windows x86 (B11);
the bounded-buffer regression passes in debug and release after repair.
Repaired unrestricted acceptances pass1880/0 on both Windows x64 and x86,
with379 production bindings,759 required proof identities and413 identical
source hashes. All12 selected controls pass on each target (4 equivalent,
8 intended semantic rejections). Each provenance audit reconciles4956 case
hashes and345 unchanged proof hashes across three paired controls. Retained
records are under `verus\evidence\2026-11-21-output-count-{x64,x86}-*`.
Acceptance of the proof root is not acceptance of the complete library.

The next caller join implements the output-settlement ledger: `Mode::Check` accounts
for the current writer prefix and records the remaining capacity; public
return must account only for the uncounted suffix. Establish the exact
subtractions and no-double-counting relation without assuming an already
correct returned count. The native-used checkpoint/finish producers now pass
combined6/0 on both widths and native public/large-boundary checks. Fresh
unrestricted1882/0 acceptance with381 production bindings qualifies on both
targets with six selected controls each (one equivalent and five semantic
rejections). Both413-entry inventories and2478 case-input hashes per target
reconcile. Records are retained under
`verus\evidence\2026-11-21-output-settlement-{x64,x86}-*`.
An exact-anchor repair required fresh acceptance and controls; interrupted
earlier replays are not accepted aggregates. Despite this producer qualification,
the complete
dispatch proof must establish their Writer/capacity entry invariants, the
single-checkpoint control-flow property and correspondence to initialized
output bytes. These obligations must not be replaced by helper preconditions.

### November20 continuation status

The repaired1840/0 snapshot's48-control replay completed; its retained
acceptance, controls and source map supersede the historical "replay runs"
notes below. The subsequent1859/0 wrapper snapshot has acceptance but
interrupted controls, so it was not fully qualified.

The input-counter continuation is now checked jointly with its append and
chunking lemmas (5/0). Two previously failing lemmas were repaired without
changing their statements. Both public input-accounting sites use the same
modular helper; the valid-input wrap regression passes debug/release.
Fresh unrestricted acceptance passes1864/0 with375 production bindings,
753 required proof identities and411 registered inputs. All ten accounting
and71 wrapper controls pass:21 equivalents1864/0 and60 intended rejections1863/1.
All411 identities,33291 case-input hashes and1026 unchanged proof hashes across
nine paired controls reconcile. Genuine records are retained under
`verus\evidence\2026-11-20-wrapper-accounting-*`.
See `verification-results.md` for native outcomes and the distinction between
root acceptance, selected-control qualification and whole-library coverage.

The next connected theorem still needs actual State-owned input/output history
and cursor/ownership invariants, not additional successful-helper premises.
The current counter theorem assumes the supplied consumed-byte count is
correct. The wrapper theorems do not discharge exact cache provenance,
dictionary acceptance, complete optional-header/checksum processing or progress.
Final independent human interpretation review cannot be replaced by another
solver run.

### Stage6: independent bit-writer foundation

Current symbol-ledger induction target: initialized frequency mass is one
(EOB), initialized storage has zero records, and each actual literal event
increments both record count and literal frequency mass exactly once. With
at most32768 allocated record slots and one reserved slot, derive the tally
headroom rather than requiring it separately. The actual composed literal
producer now passes12/0 with its storage/tally dependencies; it preserves exact
frames, the count ledger and the next-record/flush boundary. Native91 encoder
tests both configurations, four release storage tests, reference comparisons
and lint pass. Fourteen preceding focused storage/tally controls passed;
five new composition controls passed1 equivalent12/0 and4 rejections11/1.
Fresh unrestricted acceptance passes1470/0 with226 bindings. Eleven selected
full controls pass4 equivalents1470/0,6 incorrect1469/1 and1 paired1468/2.
All318 source identities,3498 case hashes and190 unchanged paired proof hashes
reconcile. Latest fully qualified snapshot is1470, not a coverage percentage.

Next join: establish the count ledger through actual block initialization,
match storage, iteration and State control flow, then derive distance and
code-length dummy funding and cost budgets. The formerly unsupported raw
two-byte store is now replaced by qualified typed copying under the pinned
standard-library contract, retaining its observed CPU-workaround code shape.
Exact per-symbol history,
ownership and complete emission/stream correspondence remain separate work.
The next cost-join candidate passed12/0 in the existing development root:
normalize first-pass/reassignment costs into frequency times final code length
plus extras, identify archive mass, and bound costs by that mass. These facts
are now integrated into the actual constructor, passing19/0 and
expanded23/0 with first-pass/independent extra-bit obligations. Actual
`tree_build` exports `optimal_out >= optimal_in + input_frequency_mass` even
after dummy debits, plus frequency-derived upper bounds. Three constructor
tests pass in normal/debug-counter/release builds and lint passes. Nine focused
controls pass across the cost and minimum-length scopes. The actual constructor
also exports a minimum-static-length lower bound with exact dummy debit.
These changes now qualify1482/0 with226 bindings:9 full controls pass3
equivalents1482/0,4 incorrect1481/1 and2 incorrect1479/3;320 source identities,
2880 case hashes and192 unchanged independent proof hashes reconcile.
Still specialize the bounds to actual static
tables and derive concrete State budgets, then compose the sequential-tree caller.

The actual fixed literal/distance constant producers now pass combined27/0
with independent literal wire-order correspondence. Exact cells, lengths,
minimum7/5 and dummy debit8/5 are checked without changing the original table
values. Native encoder/debug-counter, reference and lint checks pass.
Twelve focused controls pass3 equivalents27/0 and9 rejections26/1, including
paired corruption rejected by the independent wire theorem. Fresh unrestricted
acceptance qualifies1509/0 with248 bindings:12 full controls pass3
equivalents1509/0 and9 rejections1508/1;325 identities,3900 case hashes and194
unchanged independent proof hashes reconcile. Next connect actual descriptor
metadata/extra-bit tables and sequential literal, distance and code-length
construction, deriving later dummy funding from earlier results rather than
assuming successful entry costs.

Actual extra-bit/wire-order producers and the extracted header trimming/cost
update now pass7/0. The latter consumes the checked shared `ORDER` initializer,
closing that concrete producer/caller join. Native92 encoder tests with debug
counters, release boundary regressions, reference comparisons and lint/formats
pass; nine focused controls pass2 equivalents7/0 and7 rejections6/1. This next
tranche qualifies1516/0 with254 bindings: nine full controls pass2
equivalents1516/0 and7 rejections1515/1;327 identities and2943 case hashes
reconcile. Its total helper contract
preserves the original rank2 fallback; proving the real constructed BL tree
has a nonzero rank at least3, counter headroom, and all sequential-tree entry
conditions still belongs to the enclosing caller induction.

The next constructor join now exports positive-frequency/nonzero-length
correspondence and configured maximum lengths through actual length
completion, canonical assignment and tree construction (focus14/0).
An expansion induction and actual scanner contracts connect a surviving
positive length to a positive BL literal-symbol frequency. Header selection
exports a corresponding minimum retained rank (focus19/0). Combined controls
pass35/0 for equivalents and reject the selected defects. Fresh unrestricted
acceptance qualifies1518/0 with254 bindings: nine full controls pass4 equivalents
and5 intended rejections;327 identities,2943 case hashes and194 unchanged
independent proof hashes across2 paired controls reconcile.
Next compose these actual contracts through the sequential caller,
including static descriptors, cost funding and State entry/ownership; do not
replace those remaining premises with supplied successful stages.

The actual fixed constants and `StaticTreeDesc` initializers are now imported
from shared production modules. Their contracts discharge exact table/extra-bit
references, sizes, bases, widths, fixed costs and wire order; focus22/0 passes
for descriptors/constants/parameters/metadata and25/0 for fixed factories and
constants. Native encoder, release constructor/reference and lint checks pass.
Ten focused controls pass2 equivalents22/0 and8 incorrect21/1; unrestricted
qualification reaches1535/0 with271 bindings,2 equivalent full controls and8
intended rejections. All330 identities and3300 case hashes reconcile.
Next compose the actual descriptor-level constructor and sequential
literal/distance/BL caller with real input-frequency and counter budgets.
The next boundary must derive distance dummy funding from the preceding literal
tree, bound BL frequencies from the actual paired scanner, and carry a surviving
positive BL literal through construction into header selection. Public State
entry and the SymBuf frequency ledger remain separate prerequisites; do not
silently assume them from helper-level bounds.

The actual descriptor-level constructor and its initialization factories now
pass20/0 with final-tree canonical/histogram facts, static metadata preservation,
symbol survival and cost bounds. Native descriptor differential, encoder,
release reference and quality checks pass; eight focused controls pass2 equivalents
and6 intended rejections. Fresh qualification reaches1542/0 with275 bindings,
eight controls,332 source identities and2656 case hashes reconciled.
The first unrestricted run passes1542/0 with275 bindings, but full controls
stopped when the harness mistook the known Clone warning for an unsupported
translation error. Exact-warning classification is tested; fresh qualification
of the changed harness succeeded, not transferred from the previous source hash.
Generic `TreeDesc::EMPTY` alias contracts hit a
pinned-tool limitation; only its actual const factory is verified, not the
alias. Derived non-Copy Clone specs remain unavailable and explicitly unclaimed.
Next discharge sequential frequency/funding/headroom joins and retain these
initializer/copy gaps alongside State/SymBuf ownership obligations.

The actual sequential L/D/BL caller has now been extracted into native-used
`tree_sequence::build` and passes12/0 from raw frequency/counter inputs.
It derives dummy funding, BL scanner mass/product bounds and headroom inside
the execution, preserving EOB, canonical prefixes/complete histograms and
non-fallback header rank. Native94 encoder/debug-counter tests, five release
constructor tests, three release references and quality checks pass.
Eight focused controls pass2 equivalents12/0 and6 intended rejections.
Fresh qualification reaches1546/0 with276 bindings: two full equivalents1546/0,
five incorrect1545/1 and one incorrect1544/2. All335 identities and2680 case
hashes reconcile. The next producer
boundary is the State/SymBuf ledger: prove raw frequencies, EOB/other-symbol
presence and reset counters from actual stored tokens, without assuming them
at the public API. Exact emitted cost/bitstream and ownership remain separate.

The initialized storage/literal-history join now passes13/0. Actual block
initialization uses shared tree/counter/storage reset with the original order;
its contract establishes an empty record history and exact literal histogram.
Actual literal tally conserves per-byte frequency minus stored occurrence count,
so initialization supplies the zero-discrepancy invariant without adding a
successful-history premise to the existing tally domain. Nonzero-distance
records are excluded from literal counts. Native95 encoder/debug tests, five
release storage tests, three reference comparisons and quality gates pass.
Fifteen focused controls pass4 equivalents13/0,8 incorrect12/1 and3 incorrect11/2;
fresh qualification reaches1550/0 with277 bindings. The additional recursive
specification termination check passes1/0 separately;15 full controls,335
identities,5025 case hashes and196 unchanged paired proof hashes reconcile.
Next prove the
actual match symbol mapping and length/distance ledger; raw match storage,
SymBuf ownership/iteration and whole-State induction remain open.

The actual length/distance mapping prerequisite now passes25/0: shared original
table constants/factories and native-used lookup helpers refine RFC1951 bases
and extra-bit intervals, including length258 and compressed distance groups.
All827 table cells are unchanged. Independent endpoint obligations and exhaustive
native mapping tests cover256 lengths and32768 distances;97 encoder/debug tests,
three reference comparisons and quality gates pass. Thirteen focused controls
pass4 equivalents25/0,8 incorrect24/1 and1 incorrect23/2, including paired
rejections by unchanged endpoint contracts. Fresh qualification reaches1568/0
with290 bindings:13 controls,340 identities,4420 case hashes and396 unchanged
paired proof hashes reconcile. The session audit estimate was corrected to the
observed count after identity review; no registered source or log was changed.
The actual match-frequency helper now connects both selected RFC symbols to
exact per-slot increments and frames, EOB preservation and alphabet masses.
Six interval uniqueness/order lemmas supply the symbol identity proof.
Fresh combined focus passes35/0;12 focused controls pass4 equivalents35/0,
6 incorrect34/1 and2 paired33/2. Native98 encoder/debug tests,3 release tally
regressions,3 reference comparisons and quality gates pass. Fresh unrestricted
qualification reaches1575/0 with291 production bindings:12 full controls,
340 source identities,4080 case hashes and396 unchanged paired proof hashes
reconcile at4e4c/dfb5.
Next connect exact length/distance occurrence histories and derive constructor
entry budgets from the record ledger; raw storage and State/ownership remain
separate.

The next histogram induction now passes17/0, or48/0 with actual mapping/table
dependencies. Initialized literal/length/distance histograms are connected to
the actual reset. Literal storage preserves the length histogram; match tally
preserves all three under a logical match-record append, with unchanged runtime
bodies and entry domains. Eight focused controls pass4 equivalents48/0,
2 model46/2 and2 paired45/3, including the independent mixed-record RFC fixture.
Native98 encoder/debug tests,5 release storage tests and quality gates pass.
Fresh qualification reaches1579/0 with291 bindings at4839/1903:8 full controls,
340 identities,2720 case hashes and396 unchanged paired proof hashes reconcile.
Logical append preservation is not a proof of
the raw match-store append, history validity, owner/iterator or State induction.

The actual post-store match-tally/flush suffix now passes18/0. It derives
increment headroom and literal/distance-with-padding bounds of32768 from the
already-advanced record-count ledger and reserved-slot capacity, while keeping
that ledger as an explicit caller premise. Six focused controls pass2
equivalents18/0 and4 incorrect17/1. Native99 encoder/debug tests,6 release
storage tests,3 reference comparisons and quality gates pass. Fresh qualification
reaches1580/0 with292 bindings atb41d/713f:6 full controls,340 source identities
and2040 case hashes reconcile. The original raw store and complete State
induction remain open.

The actual stored-record decoder is now shared with the native iterator and
passes12/0 with its history model/proofs. Equivalent checked little-endian
arithmetic replaces an unsupported intrinsic without a trust shim; raw storage
is untouched. Four focused controls pass2 equivalents12/0 and2 incorrect11/1.
Native100 encoder/debug tests,7 release storage tests including all65536
distance values,3 reference comparisons and quality gates pass. Fresh
qualification reaches1581/0 with293 bindings at a520/087b:4 full controls,
340 identities and1360 case hashes reconcile. Iterator traversal/ownership
remain open; next connect the actual
length/distance word builders to their extra-bit/RFC interpretation.

The actual const length/distance builders and dynamic concatenation now share
checked production bodies with native callers. Combined focus passes60/0:
exact supplied-tree prefix, RFC numeric extras, clean bits and length-first
composition with total width at most48. Only selected nodes need nonzero clean
codes. Sixteen field/mapping controls and seven pair controls pass, including
coordinated code/model reversal rejected by the independent ordering theorem.
Native101 encoder/debug tests, exhaustive field regressions, reference
comparisons and quality gates pass. Fresh unrestricted qualification reaches
1595/0 with298 bindings at2cd3/97bb:23 full controls pass9 equivalents and14
semantic rejections;343 identities,7889 case-input hashes and600 unchanged
independent proof hashes across6 pairs reconcile.
Next connect actual fixed precomputation and constructed-tree readiness to
these contracts, then compose actual bitwriter emission. The returned packed
word is not yet a proof of physical output or full State/iterator ownership.

The next fixed-path join now passes98/0 with its actual table factories:
compile-time length precomputation and its actual constant binding, checked
`u16` narrowing, and optimized fixed-match concatenation. Readiness is derived
from the actual fixed tables, leaving only the distance-domain premise.
Eleven targeted controls and two coordinated order controls pass; native102
encoder/debug tests,4 release mapping/packing regressions, references and
quality gates pass. Fresh qualification reaches1604/0 with301 bindings at
f99b/5795:13 full controls pass5 equivalents1604/0,7 incorrect1603/1 and1
paired1602/2;343 identities,4459 case hashes and200 unchanged independent
proof hashes reconcile.
Constructed-tree readiness now qualifies1607/0 with301 bindings at17af/ee50.
Actual tree-build/descriptor/sequential contracts preserve clean nonzero
codewords for positive original frequencies; a logical-record induction and
histogram bridge derive the dynamic packer's selected-node premises. Entry
domains and executable bodies are unchanged. Ten full controls pass5
equivalents1607/0,2 incorrect1605/2,2 incorrect1604/3 and1 paired1606/1;
343 identities,3430 case hashes and200 unchanged proof hashes reconcile.
Next connect physical Pending writes and bitwriter output, retaining the
separate obligations that raw storage/State supplies valid histories and borrows.

The actual typed Pending write/append producers now qualify1612/0 with303
bindings at eab6/ff7c. They establish exact initialized bytes, the full
outside-range frame and logical prefix concatenation using the official pinned
standard-library initialization contract. Eleven full controls pass5
equivalents1612/0 and6 incorrect1611/1;344 identities,3784 case hashes
and200 unchanged proof hashes reconcile. Native103 encoder/debug tests,
3 Pending release tests, references and quality gates pass.
Lifecycle/metadata composition subsequently qualifies1615/0 with304 bindings
at03ac/cace. It carries initialized views through reset/drain/rewind and
composes preparation, writing and count commit. Twelve full controls pass4
equivalents1615/0,6 incorrect1614/1,1 incorrect1611/4 and1 paired1613/2;
344 identities,4128 case hashes and200 unchanged proof hashes reconcile.
Next compose physical bit-writer emission with these initialized views.
Ownership and whole-State induction remain separate.

The actual whole-octet flush and alignment joins now pass30/0 with their
storage and serializer dependencies, plus13 focused controls and the existing
native register-boundary/failure-ordering matrix. They prove initialized
physical bytes, exact Pending count/frame, residual bits or zero padding and
final-octet usage. Fresh qualification reaches1617/0 with306 bindings at
ef08/1c95:13 full controls pass5 equivalents1617/0,7 incorrect1616/1
and1 paired1612/5;344 identities,4472 case hashes and400 unchanged
independent proof hashes reconcile.
The following join connects the actual overflow emission, preserving its deliberately
pre-emission register mutation and deriving premises from `bit_send::prepare`.

The actual overflow producer now passes21/0 with prepared-prefix preservation
and Pending dependencies. Nine focused controls, six native bit-writer tests
in both debug-counter/release configurations, references and quality gates
pass. Fresh qualification reaches1618/0 with307 bindings at6e89/6a71.
Nine full controls pass4 equivalents1618/0 and5 intended rejections1617/1;
344 identities,3096 case hashes and200 unchanged independent proof hashes
across2 paired controls reconcile. The following capacity subtheorem now
integrates the31-bit actual fixed-word bound and tighter constructor costs.
Actual descriptor constants establish13/18 prefix-plus-extra maxima; finishing,
raw/descriptor construction and the sequential caller forward weighted bounds
with dummy debits. Under the established descriptor maxima and the additional
distance-mass < literal-mass condition, the sequential caller exports
`fixed <= 31 * literal_mass + 8`. Its entry domain is unchanged.
The combined focus passes50/0;11 selected focused controls and constructor/
match-word native gates pass. Fresh unrestricted qualification reaches1623/0
with307 bindings at42ed/9ec0:11 controls pass4 equivalents1623/0 and7
intended rejections1622/1;344 source identities and3784 case hashes reconcile.
Next connect the reserved record slot, actual block-choice byte rounding and
incoming Pending/register state. Neither word width nor a cost-counter bound
alone proves sufficient capacity at every public call.

The actual block-cost rounding, forced-fixed minimum and stored/window guard
are now shared checked helpers. The sequential constructor conditionally
exports their record-budget premise; for128..32768 slots the rounded fixed
cost plus9 bytes fits four bytes per slot, with a separate stored-branch
arithmetic proof. Live focus10/0,9 focused controls, three native regressions
in both configurations, reference comparisons and quality gates pass.
Fresh qualification reaches1631/0 with310 bindings at071b/5cd2:11 full controls
pass4 equivalents and7 intended rejections;348 identities,3828 case hashes
and202 unchanged independent proof hashes across2 pairs reconcile.
Available Pending space, actual emitted-bit
cost correspondence and complete State ownership still need producer joins.
The typed two-byte match store is now integrated and passes live13/0 with
independent record proofs, eight native tests in both configurations,
reference comparisons, quality gates and retained16-bit-store code generation.
Nine focused controls pass, including independent paired-record rejection;
fresh6b7f/ec4f qualification passes1633/0 with311 bindings,9 full controls and
348-source provenance reconciled. An isolated composed storage/counter/tally
transition passes17/0, preserving validation order and joining actual records
to all three histograms and the reserved-slot/frequency ledger. Ten focused
controls and nine actual-adapter native tests in both configurations pass.
Literal-only function focus1/0 additionally closes untouched distance-histogram
preservation, with two more controls. Both are now integrated and pass live28/0
including the shared lookahead constant. Nine native storage regressions in both
configurations, three reference comparisons and quality gates pass. Fresh97d5/
ccfa qualification passes1635/0 with313 bindings:14 controls and348-source
provenance reconcile. The theorem remains conditional on typed
views and entry invariants, not a proof of raw ownership or whole State history.

The next isolated fixed-cost projection passes19/0: selected-leaf induction
and archive permutation expose a direct symbol-indexed frequency/width sum
through actual canonical finishing and raw-tree construction, retaining the
exact dummy debit. Ten focused controls pass, including coordinated zero-cost
model corruption rejected independently. This removes archive-order dependence
from that cost result, not dummy-padding or emitted-stream correspondence.
It is now integrated and passes live19/0; five native constructor regressions
in both configurations and quality gates pass. Freshe2ca/bc36 qualification
passes1638/0 with313 bindings:12 full controls and348-source provenance reconcile.

An isolated dummy-cancellation continuation passes36/0. It connects the exact
fixed debit to the original unpadded frequency sum, with zero/one/two-dummy
cases and checked zero-extra-bit facts from the actual L/D descriptors.
The sequential constructor conditionally exports that exact L/D sum without
narrowing its existing entry domain. Nine focused controls pass after an
explicit checked commutativity checkpoint. It is now integrated and passes
live36/0, five native constructor regressions in both configurations, and
quality gates. Fresh8710/54af qualification passes1642/0 with313 bindings;
11 controls and348-source provenance reconcile. The remaining cost join is from
frequency histograms to actual record-word and emitted-bit totals.

The next isolated record-size step passes34/0: RFC interval coverage and existing
uniqueness justify deterministic length/distance codes; actual fixed-match packing
exports their exact combined size. Eleven focused controls pass; the promoted
source passes live34/0, four native packing regressions in both configurations,
and quality gates. The1647/0 unrestricted run passes its11 semantic controls,
but its audit rejects declared proof-file mutations in two paired cases.
The strict audit is unchanged; corrected pairs now leave all proofs untouched.
This run is not qualified;1642 remains the qualified snapshot.
Next derive the histogram-to-record sum including EOB; iterator,
physical emission and State ownership/capacity remain separate.

An independent continuation now passes20/0 for that histogram-to-record join:
exact predecessor histograms and frequency-delta induction establish the record
sum plus7-bit EOB. Actual RFC static descriptors and the sequential constructor
export the conditional result with unchanged entry domains. Ten focused
controls pass; promotion now passes integrated live54/0, six native constructor
regressions in both configurations and quality gates. Corrected paired focus
passes equivalent54/0 and incorrect51/3 without modifying proofs; fresh
combined21-control qualification passes1651/0 with313 bindings. All21 controls
and348-source provenance reconcile. Full State history and physical
iteration/emission remain open.

An isolated follow-on passes25/0: actual initialization/storage/tally preserve
valid record distances without narrowing generic input domains; normative
record sizes yield the sequential-constructor bound8*n+7..31*n+7. Ten focused
controls pass2 equivalents25/0 and8 incorrect24/1. Promoted live25/0, nine
storage and six constructor native tests in both configurations, and quality
gates pass. Fresh qualification49a6/29fa passes1654/0 with313 bindings and12
controls (3 equivalents and9 semantic rejections);348 live/frozen identities,
4176 case hashes and202 independent proof hashes reconcile. This closes local producer premises,
not the remaining raw ownership/State/physical output obligations.

Compiler probes confirm unsupported `chunks_exact`, while a custom native
record iterator proves `next`, exact `size_hint` and constant-time `count`
against official vstd iterator laws at3/0 without local assumptions. This is
unregistered capability evidence only. Next investigate a same-source iterator
migration with native behavior checks; raw SymBuf ownership remains separate.

An isolated same-source iterator migration now passes10/0 with four candidate
production bindings and ten native adapter tests in debug and optimized builds.
It preserves exact size/count, trailing-byte and exhaustion behavior, uses the
existing checked decoder, and proves official vstd laws with private byte
storage. Ten focused controls pass2 equivalents10/0 and8 semantic rejections;
promotion followed the successful live-source audit. Live10/0, ten storage
tests in both configurations, three reference-compression tests and lint/formats
pass. Fresh688c/4fa8 qualifies1658/0 with317 registered bindings:
12 controls,348 live/frozen identities,4176 case hashes and202 unchanged
independent proof hashes reconcile.
Actual SymBuf raw ownership and whole State/emission-loop induction remain separate.

The independent physical-send composition candidate passes2/0, joining actual
prepare/overflow-write calls under typed-slice capacity and clean-register
premises. It exports exact pending/cache counts, initialized prefix extension,
storage frame and concatenated emitted/cached bits. Two helper regressions pass
debug/optimized, including exact capacity, every count/width and failure order.
The tuple-equivalent control passes2/0; an intended bitwise-identity equivalent
was not discharged automatically. It was changed to an arithmetic identity;
that equivalent passes2/0 and eight negative controls reject1/1.
Eight actual BitWriter/helper regressions pass in an isolated complete native
snapshot in both configurations, with lint/formats. After the iterator audit,
promotion passes live2/0, eight BitWriter/helper tests in both configurations,
three reference-compression tests and quality gates. Fresh12-control
qualificationb211/b38d passes1659/0 with318 bindings/349 inputs:12 controls,
4188 case hashes and202 unchanged independent proof hashes reconcile, including
the final live-source audit.
Raw Pending ownership and full State induction
are still separate.

The next isolated fixed-record word producer passes5/0: every valid stored
literal/match produces its normative record width and clean RFC fields.
The actual fixed-block loop delegates through a unified BitWriter method,
preserving trace/debug order and the quick encoder's existing match-only
method. Six native packing/emission tests pass in both configurations, plus
lint/formats. Twelve focused controls pass3 equivalents5/0 and9 incorrect4/1.
All five promoted files match the candidate; live5/0, six packing/emission tests
in both configurations, three reference-compression tests and quality gates
pass. Fresh54a7/4f72 qualifies1660/0 with319 bindings/349 inputs:14 controls,
4886 case hashes and202 independent proof hashes reconcile with live source.
The record-loop/State induction boundary remains open.

The isolated cursor-cost continuation passes26/0: bidirectional concatenation
validity, additive costs and head removal strengthen actual `next` with exact
positive cost consumption and zero-cost exhaustion. Closed ghost views retain
private model/storage boundaries; entry domains and execution are unchanged.
Ten native storage/iterator tests in both configurations and quality gates
pass. Ten focused controls pass2 equivalents26/0,4 incorrect25/1 and4
incorrect24/2. All three promoted files match the candidate; live26/0 and
native/quality gates pass. Fresh acceptancebb1f passes1663/0 with319 bindings
and349 inputs. Twelve controls3394 pass3 equivalents1663/0,4 incorrect1662/1,
4 incorrect1661/2 and1 paired incorrect1659/4. The completed audit reconciles
349 live identities,4188 case hashes and202 unchanged independent proof hashes.
At this milestone the qualified baseline was1663.

Next establish the typed-slice fixed-block loop theorem. For
`T = incoming_cached_bits + fixed_record_sum(records) + 7`, derive exactly
`8 * (T / 64)` emitted bytes and `T % 64` residual bits, together with
initialized-prefix/frame preservation and concatenated RFC record fields plus
EOB. Derive each write's capacity from the total budget rather than assuming
per-iteration headroom. Preserve tracing, debug accounting and failure order.
The raw SymBuf/Pending ownership and whole State/stream induction remain
separate caller obligations.

The isolated fixed-block-loop candidate now passes13/0 for exact output/count,
clean cache, total-budget headroom and the storage frame. Explicit checked
loop-exit exhaustion resolves the initial12/1 conservation failure.
Candidate State/BitWriter/Pending adapters use the helper. Extended focus
passes40/0 for initialized output, preserved initialized prefix and exact
incoming bits followed by normative record fields and EOB. Seven packing/
emission tests in debug-counter and release, three reference comparisons and
quality gates pass. Thirteen focused controls pass2 equivalents40/0,
10 incorrect39/1 and1 incorrect37/3. All12 promoted files match the candidate;
live focus/native/quality gates pass. Freshaa46/3ea4 qualifies1671/0 with
320 bindings/350 inputs:8 controls pass2 equivalents1671/0,5 incorrect1670/1
and1 incorrect1667/4. The completed audit reconciles350 live identities,
2800 case hashes and404 independent proof hashes across4 multi-edit controls.
The audit driver's expected multi-edit inventory was corrected from2 to4;
existing frozen proof/control results were not changed or rerun.

In parallel, the isolated dynamic-record-word producer passes23/0 with exact
supplied-tree widths and literal/match field relations. Its actual dynamic
block adapter passes nine native tests in both configurations, three reference
comparisons and quality gates. Fourteen focused controls pass3 equivalents23/0
and11 incorrect22/1 after replacing an unproved full-slice equivalent with
`lc + 0`, without changing production proofs. All7 promoted files match the
candidate; live23/0 and native/quality gates pass. Fresh31b8/3b0e qualifies
1673/0 with321 bindings/350 inputs:8 controls,2800 case hashes and202 unchanged
independent proof hashes across2 paired controls reconcile with live source.

The isolated dynamic-block loop now passes43/0 for the next induction:
derive the dynamic loop's
per-write headroom from the sum of exact record widths and the supplied EOB
width. Preserve initialized output/prefix/frame and emitted-plus-cached fields
as in the fixed loop. Actual candidate adapters pass nine native tests in both
configurations, three reference comparisons and quality gates. Twelve focused
controls pass2 equivalents43/0 and10 incorrect42/1. All10 promoted files match
the candidate; live43/0 and native/quality gates pass. Fresh acceptancee4fb
qualifies1679/0 with322 bindings/351 inputs: eight full controls8f14 pass,
351 source identities/2808 case hashes and202 unchanged independent proof
hashes across2 multi-edit controls reconcile with live source.

The next isolated constructor-readiness join passes26/0. Literal positivity
and the existing match histogram bridge connect every record's selected nodes
to the sequential constructor's actual positive-frequency survival guarantee;
the actual constructor exports dynamic-record readiness and EOB readiness.
Six constructor tests in both configurations and quality gates pass; eight
focused controls pass2 equivalents26/0 and6 incorrect25/1. Four exact candidate
files were promoted against1679; live26/0 and native/quality gates pass.
Freshdc9c/1a51 qualifies1681/0 with322 bindings/351 inputs: ten controls,
3510 case hashes and202 unchanged independent proof hashes reconcile with live.
An isolated next payload-cost join passes28/0: original
frequencies weighted by final code lengths and RFC extras equal EOB plus the
dynamic record sum. Native gates and nine focused controls pass.
The dependent budget join passes57/0: actual finishing costs normalize to
frequency-weighted final code lengths; positive dummy lengths cover debits;
scanning preserves weighted costs. The actual sequential constructor derives
`optimal >= payload + 14 + 3 * (max_blindex + 1)`. Native gates and twelve
focused controls pass. Eight exact files were promoted together; live57/0 and
native/quality gates pass. Fresh62d3/6c20 qualifies1686/0 with322 bindings and351
inputs: twelve controls,4212 case hashes and202 unchanged independent proof
hashes reconcile with live source.

The next header-readiness candidate passes13/0, native gates and eight focused
controls. Its dependent deterministic-schedule join passes27/0: actual scans
export complete left/right schedules, and the actual constructor reuses
schedule uniqueness to prove usable BL codewords for every complete pair,
with an existence witness. Six constructor/four scan tests in both builds and
quality gates and eleven focused controls pass. The dependent complete
code-length-stream cost join passes28/0 and native/quality gates; eleven focused
controls pass2 equivalents28/0 and9 incorrect27/1. Eight files were promoted;
live28/0/native gates pass. Fresh51b9/73d9 qualifies1691/0 with322 bindings:
fourteen full controls,351 source identities,4914 case hashes and202 unchanged
independent proof hashes across2 multi-edit controls reconcile.
Actual `optimal`
now covers payload plus the complete scheduled RLE code-length cost and header
prefix, conditional on the RFC metadata identities.
The next isolated actual header-token field producer passes13/0 and twelve
focused controls, including producer/model corruption. Its dependent physical
two-send emitter passes2/0, exact initialized-byte/cache/frame/capacity contracts
and native gates; nine focused emission controls pass. Five native scan
tests now include success and partial-failure state equivalence to the original
separate sends. Eight exact grouped files were promoted; live14/0/native gates
pass. Fresh2ac6/58e4 qualifies1693/0 with324 bindings/353 inputs:
fourteen controls,4942 case hashes and202 unchanged independent proof hashes
reconcile. The next actual run planner passes17/0 and eleven focused controls.
Its dependent complete RLE-run emitter passes18/0 and six native scan tests
both builds, references and quality gates; ten focused controls pass.
It preserves exact initialized bytes/cache, cost/count/frame and partial-failure
native behavior for the nonempty1..3-token group. Ten exact files were promoted;
live18/0/native gates pass. Fresh396d/735b qualifies1699/0 with326 bindings:
fourteen controls,354 identities,4956 case hashes and202 unchanged independent
proof hashes reconcile. The next typed whole-tree sender should use the existing
`unique_boundary` theorem to consume the constructor's complete schedule and
carry the accumulated physical bytes/cache and remaining-token cost ledger.
That actual whole-tree sender now passes isolated8/0, seven native scan tests
both builds, references/quality gates and ten focused controls. Its postcondition
includes exact cumulative initialized output/cache and RFC expansion to the
supplied tree lengths. A dependent actual count-field producer passes24/0 and
native gates, recovering all three counts through the independent RFC decoder
model. Ten count controls pass, including paired encoder/model corruption.
Eight exact grouped files were promoted; live32/0/native gates pass. Fresh
a9cc/8e28 qualifies1702/0 with328 bindings/356 inputs: fourteen controls,
4984 case hashes and202 unchanged independent proof hashes reconcile.
The physical prefix now qualifiesc08d/12ab at1710/0 with330 bindings/359
inputs: the actual5/5/4-bit count sends and three-bit BL wire-order lengths
reconstruct the independent decoder's counts and padded length array.
Live focus7/0, eight native header regressions both builds and quality gates
pass. Fourteen full controls,5026 case hashes and204 unchanged independent
proof hashes reconcile. The next actual constructor-to-codebook identity
chain passes59/0: unused leaf frames and zero-suffix canonical invariance
derive a full-alphabet BL codebook whose stored codewords match the lengths
decoded from that physical prefix. Ten focused controls and native gates pass;
twelve files are promoted and freshc98d/f6ff qualifies1715/0 with330
bindings/359 inputs. Ten full controls,3590 case hashes and204 unchanged
independent proof hashes reconcile. The isolated next sender refinement
connects physical length streams to canonical codewords and RFC extra bits;
its expanded count/prefix/tree scope passes22/0. Seven preceding focused
canonical-stream controls and native gates pass.
The isolated actual prefix/two-stream composer and constructor readiness now
pass25/0; nine native header tests in both configurations, three references
and quality gates pass. Full physical bit history, RLE expansion and cumulative
header capacity are proved under entry premises. Fifteen focused controls
pass and14 files are promoted; fresh acceptance passes1718/0 with331
bindings/361 inputs. After correcting literal diagnostic expectations, fresh
862f/e5f0 qualifies1718/0 with all15 controls,5415 case hashes and204 unchanged
independent proof hashes reconciled.
The next isolated complete header/payload sender and constructor cost bound
pass13/0 with native gates and ten focused controls after abstracting
header contracts to resolve resource sensitivity. Eleven files are promoted;
live gates pass and fresh0997/8d9c qualifies1720/0 with332 bindings/363 inputs.
Ten full controls,3630 case hashes and204 unchanged independent proof hashes
reconcile. The canonical payload field relation and constructor-derived
domains pass9/0, ten focused controls and native gates. Seven files are
promoted; live gates pass and freshb1d5/8d60 qualifies1726/0 with332 bindings,
365 inputs, ten full controls,3650 case hashes and206 unchanged proof hashes.
The next decoder-prefix bridge passes13/0 and ten focused controls; three
proof/model/control files are promoted and live focus/formats pass.
Fresh3dfb/1faa qualifies1730/0 with332 bindings/365 inputs, ten full controls,
3650 case hashes and206 unchanged independent proof hashes.
The next physical dynamic-block composer adds BFINAL/BTYPE before the
canonical header/payload/EOB. It passes14/0 and ten focused controls; seven
files are promoted and live native/quality gates pass, including ten header
tests in each configuration and invalid-count assertion-order coverage.
Freshfec8/9b65 qualifies1731/0 with333 bindings/366 inputs, ten full controls,
3660 case hashes and206 unchanged independent proof hashes.
The actual cost selector now exports a conditional bound for framed writes
and final alignment from rounded constructor costs and the fixed record
budget. Focus24/0,13 focused controls and native gates pass; five files
are promoted. Fresh8062/882c qualifies1733/0 with333 bindings/366 inputs,
13 full controls,4758 case hashes and206 unchanged independent proof hashes.
The subsequent isolated final-octet history join passes39/0, ten focused
controls and native gates. Four files are promoted; live39/0 and native gates
pass. Fresh5c73/6f0c qualifies1734/0 with333 bindings/366 inputs, ten full
controls,3660 case hashes and206 unchanged independent proof hashes.
Final alignment remains after State reset.
The next isolated scalar match-prefix producer passes3/0, eight focused
controls and native gates; it is included in the joint promotion below.
SIMD/dispatch, raw pointer and original-input
match-discovery joins remain open.
The isolated fixed-frame composer passes13/0 and native gates; combined
scalar-search/framing/finalization focus passes45/0. Ten framing controls
pass. Scalar prefix and fixed framing are grouped for one guarded
promotion/qualification. Eleven files are promoted against1734 after explicitly
hash-guarding the preexisting newly registered comparison file; live45/0 and
native gates pass. Freshba7a/8c42 qualifies1738/0 with335 bindings/371 inputs,
18 full controls,6678 case hashes and416 unchanged independent proof hashes.
The next isolated scalar-input bridge proves RFC overlapping-copy reproduction
under explicit compared-window correspondence, with no executable change.
It passes10/0 with decoder-copy dependencies, twelve focused controls and native
gates. The next actual word-prefix producer used by match-search/RLE passes9/0,
coupled29/0 and native gates; all twenty word/history controls pass.
Seven exact files are now promoted with baseline and preexisting-file guards;
live29/0 and native gates pass. Grouped unrestricted qualification passes1744/0
with336 bindings and372 inputs;20 full controls,7440 case-input hashes and416
unchanged independent proof hashes across four paired controls reconcile.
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
Next compose the two checked prefix bytes, tail search and lookahead clipping
without changing the RLE caller's prefix-failure path.
That extracted successful-match path now passes isolated28/0 and native gates,
including the explicit RLE-strategy reference fixture; thirteen focused controls
pass. Seven guarded files are promoted; live28/0 and native gates pass.
Unrestricted qualification passes1759/0 with339 bindings, thirteen full controls,
373 source identities,4849 case-input hashes and208 unchanged independent proof hashes.
Its State/window premise producers and complete algorithm loop
remain open.
The next isolated complete RLE probe now composes the actual prefix check,
tail producer and clipping at29/0, preserving the prior short match on failure.
Twelve native tests per configuration and reference/quality gates pass;
fourteen focused controls pass. Six guarded files are promoted; live29/0 and
native gates pass. Unrestricted qualification passes1760/0 with340 bindings,
fourteen full controls,373 source identities,5222 case-input hashes and208
unchanged independent proof hashes. The probe's scan/input correspondence
still requires the real State/window producer.
The next isolated continuation passes30/0 for input shorter than the full
scan: only the preceding byte and `min(lookahead,258)` bytes must correspond
to original input; initialized padding need not. Independent distance-one
induction connects this weaker entry relation to the actual probe contract.
Thirteen native tests per configuration and reference/quality gates pass;
thirteen focused controls pass. Five guarded files are promoted; live30/0 and
native gates pass. Unrestricted qualification passes1761/0 with340 bindings,
thirteen full controls,373 source identities,4849 case-input hashes and208
unchanged independent proof hashes. This is a proof-boundary improvement, not
whole-loop or memory-ownership verification.
The next isolated actual window-to-scan caller passes32/0 and native gates.
It extracts the production slice expression, proves both slice bounds, and
derives partial scan correspondence from pointwise window/input equality.
Thirteen focused controls pass; seven guarded files are promoted and live32/0
and native gates pass. Unrestricted qualification passes1763/0 with341 bindings,
thirteen full controls,373 source identities,4849 case-input hashes and416
unchanged independent proof hashes across four paired controls. The actual State still must establish
physical bounds, initialization and that pointwise relation.
The next isolated actual window-copy producer passes34/0: it preserves the
original split/copy operations, proves exact lower-half/suffix frames and
derives post-slide scan correspondence from the pre-slide input segment.
Native comparison, fill-window regression, reference and quality gates pass;
twelve focused controls pass. Eight guarded files are promoted; live34/0 and
native gates pass. Unrestricted qualification passes1765/0 with342 bindings,
twelve full controls,374 source identities,4488 case-input hashes and416
unchanged independent proof hashes. The actual State cursor update and full
fill/slide loop still require composition.
The next isolated copy-plus-metadata caller passes35/0 and native gates,
including signed-wrap and match-reset boundaries. It connects original-input
correspondence to the actual updated cursor. The unsupported unsigned-offset
signed wrapping call is replaced by the specified signed operation using the
proved representable window-size bound, without a local trust shim.
Fourteen focused controls pass, including numeric-contract/cursor corruption
rejected by original-input correspondence. Five guarded files are promoted;
live35/0 and native gates pass. Unrestricted qualification passes1766/0 with343
bindings, fourteen full controls,374 source identities,5236 case-input hashes
and416 unchanged independent proof hashes.
The hash slide, State premises and enclosing
fill loop remain open.
The next isolated sliding guard passes36/0 and native gates. Its exact
threshold derives taken-branch cursor positivity and unshifted two-byte
input headroom for short lookahead. Integrated tests cover threshold neighbors,
both decisions and original-input reconstruction; ten focused controls pass.
Five guarded files are promoted; live36/0 and the established native/quality
gates pass. Fresh unrestricted qualification passes1767/0 with344 bindings,
ten full controls,374 source identities,3740 case-input hashes and416 unchanged
independent proof hashes across four paired controls. Paired threshold and
contract corruption is rejected by the unchanged headroom guarantee.
The next isolated capacity-accounting candidate passes38/0 and native gates,
preserving subtraction/increment order around hash sliding. Ten focused
controls pass; paired numeric-contract corruption fails the unchanged
capacity-conservation guarantee. Six guarded files are promoted; live38/0 and
native/quality gates pass. Its unrestricted qualification passes1769/0 with346
bindings, twelve full controls,374 source identities,4488 case-input hashes and
416 unchanged proof hashes across four paired cases.
The next isolated reader-accounting continuation passes40/0 and native gates:
actual bounded input decrement and post-copy lookahead increment prove exact
counts, conditional strict progress and capacity conservation. Ten focused
controls pass. Six guarded files are promoted; live40/0 and native gates pass.
Fresh unrestricted qualification passes1771/0 with348 bindings, twelve controls,
375 source identities,4500 case-input hashes and624 unchanged proof hashes across
six paired cases. Raw-copy identity and full State-loop progress remain open.
The next isolated actual RLE consumer passes43/0 and native gates. It preserves
complete remaining-input correspondence through literal/match consumption;
the actual probe derives reconstruction from that relation. Eleven focused
controls pass; ten guarded files are promoted, with live43/0 and native gates.
Unrestricted qualification passes1774/0 with349 bindings, thirteen full controls,
376 source identities,4888 case-input hashes and624 unchanged proof hashes
across six paired controls.
The next isolated sliding-preservation join passes44/0 and native gates:
actual copy/shift preserves all remaining input, not only the scan prefix.
Thirteen focused controls pass; three guarded files are promoted, with live44/0
and native gates. Its unrestricted qualification passes1775/0 with349 bindings,
thirteen full controls,376 source identities,4888 case hashes and416 unchanged
proof hashes across four paired cases. Raw-reader/State producers
and actual tally/State-loop composition remain open.
The next isolated token-history join passes49/0 and native gates. Independent
RFC-copy induction connects actual initialize/literal/matched storage to original
input prefixes under explicit history and discovery premises. Twelve focused
controls pass after explicit byte-XOR identity facts repaired a neutral
equivalent's proof failure; live focus passes51/0 after guarded promotion.
The first unrestricted attempt exposed missing frozen-source registrations;
both new history files and three proof bindings are now registered, with all378
candidate/live identities matched. Corrected qualification passes1782/0 with349
bindings, twelve controls,378 source identities,4536 case hashes and420 unchanged
proof hashes across four paired cases.
Complete State and
physical stream-decoding composition remain open.
The next isolated RLE literal-read/match-normalization producer join passes85/0
with its probe/consumer/tally/history dependencies and native gates. Eleven
semantic controls pass; seven guarded files are promoted, with live85/0 and
native gates. Qualification passes1784/0 with351 bindings, eleven controls,
379 source identities,4169 case hashes and630 unchanged independent proof
hashes across six paired cases. The next isolated actual discovery branch
passes86/0 after explicit longest-tail witness reasoning repaired the exact
minimum-run equivalence. Eleven focused controls and live/native gates pass;
five guarded files are promoted. Qualification passes1785/0 with352 bindings,
eleven controls,379 source identities,4169 case hashes and420 unchanged proof
hashes across four paired controls. The next actual
discovery/tally/consumption step passes1/0 alone and87/0 with dependencies,
preserving original-input history, positive progress, prior<3, histograms and
the exact flush result. Thirteen focused controls pass; six guarded files are
promoted. Live87/0 and native gates pass; unrestricted step qualification runs.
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
promoted; live35/0 and native gates pass. Unrestricted fixed-history qualification
runs.
The next isolated Huffman-only producer now composes literal loading, tallying
and cursor consumption through the next fill/flush boundary. Combined focus19/0
and native gates pass; all seventeen focused controls pass. Repaired exact-source
Huffman qualification passes1808/0 with356 bindings, seventeen full controls,
384 source identities,6528 case hashes and642 unchanged independent proof hashes
across six paired cases. Whole State/window and outer streaming induction remain open.
The isolated stored continuation now connects physical BFINAL/BTYPE/alignment,
LEN/NLEN emission and independent length interpretation to the actual reader's
alignment/minimal-refill/peek/parser caller. Combined16/0 passes; all22 framing
and11 reader focused controls pass, including unchanged independent paired proofs.
The reader leaves reset in its original State caller: no arbitrary-cache
losslessness theorem is claimed. A successor actual bounded transfer composes
all three budgets, initialized byte writes, exact output prefix/tail and remaining
length, with strict progress on nonempty transfers. Combined20/0, thirteen native
tests per mode, nineteen references and Clippy pass; all ten focused controls pass.
This typed input path avoids a new raw byte-to-MaybeUninit slice conversion,
using the checked literal writer. Its performance and enclosing raw State/Writer
ownership remain separate obligations. A stronger actual reader contract proves
that a successful header leaves exactly32 cached bits when entering with at most32,
so reset loses no following bits under that still-undischarged caller premise.
A public mixed fixed/empty-stored/data-stored regression passes48 input/output
chunk combinations with exact counters, prefix, stream end and trailing input;
its wire is independently decoded by standard zlib. Twenty-three exact files
are guarded against qualified1808 and promoted. Live20/0, thirteen native tests
per mode, both public regressions, nineteen references, Clippy and formats pass.
Unrestricted acceptance passes1828/0 with364 bindings and395 inputs. The first
45-control qualification stops because the stronger count32 assertion rejects
the wrong stored-header width before the previously expected precondition
diagnostic. No proof is weakened: the registry now requires the exact failed
`assert(*count == 32)` diagnostic. All395 live identities are checked for exactly
that registry-only change. Fresh repaired qualification now passes1828/0 with
364 bindings and395 inputs:45 controls give11 equivalents1828/0,33 incorrect
1827/1 and one incorrect1824/4. All395 identities,17775 case-input hashes and218
unchanged independent proof hashes across two paired cases reconcile. Genuine
records are retained as `evidence\2026-11-19-stored-stream-repaired-*`.
The next isolated actual three-bit block reader and independent encoder-tag
bridge pass25/0 and all12 focused controls, including paired BFINAL/model
corruption rejected by the unchanged independent proof. Native15 tests per mode,
both public regressions,20 references and quality gates pass.
A successor establishes cache growth bounds through the actual scalar payload
and dynamic-header readers, their loops, native header-state persistence and
table-installation caller. The joint scope passes111/0; a function-filtered
Huffman reader scope separately passes4/0. No entry domain is narrowed.
Bulk alphabet loading may temporarily reach64 bits; draining the fields leaves
at most the entry count or7 bits, rather than assuming a false32-bit intermediate
bound. The other new return contracts bound the cache by its entry count or22.
Native60 tests per mode, six public tests,20 references, Clippy and formats pass.
An off-by-one negative reaches the unchanged solver limit and is not accepted
as a semantic rejection. Only the negative registry claims are simplified to
false no-growth bounds. All11 repaired cache controls pass: four equivalents
111/0 and seven incorrect110/1, without changing proofs or resource limits.
At this focused stage neither continuation was promoted; the combined promotion
below includes both. Global State/fast-backend/raw-ownership induction stays open.
The next actual public-priming producer passes function focus1/0 and joint112/0.
The typed helper retains zero-bit no-op, negative reset, rejection frames,
16-bit request/32-bit capacity limits and exact low-first appended bits. It
preserves an entry-count32 bound; its clean-cache premise applies only to actual
append requests, not zero/reset/rejection. The public Rust caller uses this
helper through BitReader; the callback decoder retains its separate general
64-bit primitive. Native62 tests per mode, three public sync/priming tests,
21 references, Clippy and formats pass. All nine function-focused controls pass
(two equivalents1/0, seven incorrect0/1), as do both existing context-reanchored
fill controls (equivalent2/0, incorrect0/2). This focused phase was isolated;
the combined promotion below includes it. Raw State/FFI ownership stays open.
The next isolated RFC1950 header interpretation passes6/0: an actual typed
parser is called through BitReader by `Mode::Head`, and an independent theorem
classifies every CMF/FLG pair. FCHECK31, CM8, CINFO/window bounds and FDICT
are related to wire bytes, with legacy first-error ordering and window mutation.
The parser preserves the original full cached-word checksum expression for
arbitrary raw words, exact zero/four-bit consumption and remaining cache bits.
The RFC bridge separately requires a word constructed from exactly two octets;
the State must still establish that provenance and justify the following reset.
Joint reader/header/cache/priming focus passes118/0, with the separate
function-filtered Huffman reader scope4/0. Native64 tests per mode, twelve
public tests across four suites,21 references, Clippy and formats pass.
The new public tests cover64 valid streaming schedules, dictionary selection
and big-endian identifier, and six error/permission/window cases. Standard zlib
independently accepts all eight empty-stream fixtures with exact trailing input.
All fourteen focused controls pass: three equivalents6/0 and eleven incorrect5/1.
Paired FDICT/native-model corruption fails in the unchanged independent RFC
proof;402 source identities,5628 case-input hashes and222 unchanged independent
proof hashes across two paired cases reconcile. Exactly30 intended files,
combining reader/cache/priming and RFC1950 work, are guarded against qualified1828
and promoted. Live118/0 and the four Huffman checks, native64 per mode, public12,
references21 and quality gates pass. Fresh unrestricted acceptance passes1840/0
with367 bindings and402 inputs. The48-control/four-pair attempt stops when an
algebraically equivalent fill-cache contract leaves a downstream repeat-reader
NeedInput existential unproved; this is not a confirmed runtime bug.
A ghost-only repair explicitly binds zero consumed bits and the concrete
refilled-word witness, preserving all contracts and solver budgets. Focus44/0,
equivalent44/0 and false-cache41/3 pass;402 identities and804 case hashes
reconcile. Promotion guards all402 live identities and changes only that ghost
witness. Exact unrestricted replay of the two fill controls runs before a fresh
48-control qualification. Latest fully qualified remains1828, not1840.

The next isolated actual gzip marker and method/flag producer passes4/0 against
an independent all-ID1/ID2/CM/FLG RFC1952 theorem; joint scope passes122/0.
The original full-u64 magic comparison and full raw-word-to-i32 stored flags
are preserved, including error-path assignment and legacy CM-before-FLG errors.
Native65 tests per mode, fourteen public tests across five suites,58 references,
Clippy and formats pass. The new public tests cover318 valid optional-field/FHCRC
streaming schedules and48 invalid-method/reserved-bit schedules in gzip-only and
autodetect modes. All seven gzip fixtures are independently accepted by standard
zlib. All fifteen focused controls pass: three equivalents4/0 and twelve
incorrect3/1. All406 identities,6090 case-input hashes and336 unchanged
independent proof hashes across three pairs reconcile; paired marker and
reserved-flag corruptions fail in the unchanged independent RFC theorem.
This successor is unpromoted; header-prefix provenance, following resets, optional
field/CRC induction, dictionaries, trailers and raw State ownership remain open.

The subsequent isolated actual `zswap32` producer and independent RFC1950
four-octet theorem pass3/0; joint scope125/0. Unsupported standard endian
conversions are replaced by checked executable const byte operations, not a
trust shim. Native66 tests per mode, fifteen registered public tests and63
references pass with Clippy/formats. Eleven controls pass three equivalents3/0
and eight incorrect2/1;409 identities,4499 case hashes and226 unchanged
independent proof hashes across two pairs reconcile. Coupled native/model
outer-octet corruption fails in the independent RFC theorem. This is unpromoted.

The next actual zlib header-state producer joins parsing, distance limit,
zlib-family/checksum initialization and reset without changing error frames.
It passes8/0, with joint scope127/0, native67 tests per mode, fifteen public
tests,63 references and quality gates. The checksum equals its actual supplied
seed; its constant binding and enclosing State ownership are not proved here.
Following-payload preservation requires exactly16 counted header bits; this
does not establish the caller's exact two-octet provenance. Twelve controls pass
three equivalents8/0 and nine incorrect7/1;409 identities and4908 case hashes
reconcile. A Windows linker path-length failure is retained separately and is
not counted as a semantic rejection. This successor remains unpromoted.

The actual dictionary-ID reader in a further isolated successor now stores the
network-order value and resets the cache without changing caller order. A
general counted-cache prefix theorem passes function focus1/0; header/word
scope13/0 and joint scope129/0 pass. Native68 tests per mode, fifteen public tests,
63 references and quality gates pass. Twelve controls pass three equivalents5/0
and nine incorrect4/1;409 identities and4908 case hashes reconcile.
Payload preservation requires exactly32 counted bits; exact input provenance,
dictionary acceptance and State ownership remain open.

The next isolated actual trailer-word selector and independent RFC1950/RFC1952
four-octet theorems pass8/0. It preserves zero versus every nonzero signed gzip
family flag and the existing counter/error/reset order. Native69 per mode,
sixteen public tests,63 references and quality gates pass. A nonzero gzip CRC
fixture is independently decoded by standard zlib and exercises212 valid/error
streaming schedules. Mutation controls and unrestricted qualification remain open.
This is not yet a whole-decoder progress/accounting theorem.
Complete State composition remains open.
The full State loop and actual reader progress remain open.
State free-capacity and ownership remain open.
Real State/window producers and full match composition
remain open.
Original-input/history correspondence remains open.
Still connect constructor payload costs to emission capacity and transmitted
header/codebook identity. Bounded record distances are not yet a proof of
available LZ history or original-input correspondence; raw State ownership and
the full stream theorem remain open.

The next encoder subtheorem follows RFC1951 3.1.1: for every clean bounded
bit register, flushing whole octets preserves exactly its unflushed low-first
suffix; alignment clears the register after emitting exactly the rounded-up
prefix, with only zero padding and exact final-octet usage. Establish byte
rounding and bit correspondence first, then connect the actual post-emission
state operations without reordering pending writes or debug accounting.
Pending-storage ownership, native byte serialization, incoming register
invariants and full token/block/stream roundtrip remain separate obligations.

The actual priming insertion prerequisite now qualifies48d8/44ac at1120/0
with167 bindings. It proves exact masked word/count results, preservation of
preceding bits, low-first concatenation and clean unused bits. Canonical
dependency focus63/0, two public regressions in debug/release and lint/formats
pass. Seven controls pass2 equivalent1120/0 and5 semantic rejections1119/1;
183 source identities/1281 case-input hashes reconcile, with3 genuine records
retained. No full950-control or native-suite replay. The full public priming
loop and incoming state/ownership induction remain open. Next integrate the
proved flush-prefix/alignment byte producers and post-emission state updates.

Actual flush/alignment producers now qualifyd2ab/4bdf at1132/0 with172
bindings. Canonical75/0, native38 encoder tests,3 `ZLIB_DEBUG` boundary tests,
public priming regressions and lint/formats pass. Eleven controls pass3
equivalent1132/0,7 direct1131/1 and paired1127/5 rejections;186 identities/
2046 case hashes/112 unchanged proof hashes across2 pairs reconcile.
Three genuine records are retained. The independent bit-order theorem alone
rejects paired stride corruption0/1 despite producer-only refinement5/0.
No full961-control/native187-test or performance replay. Pending ownership,
the complete BitWriter methods and incoming caller invariants remain open.

After flushing, connect the actual nonoverflow `send_bits` branch to exact
low-first append and clean-unused-bit preservation. Its field-cleanliness and
width premises must ultimately come from the real token/tree/header producers.
Keep overflow emission, Pending ownership and debug accounting explicit; a
proof of this branch alone is not a proof of the complete bit writer.

The actual nonoverflow branch now qualifiesbf1f/e56d at1134/0 with173 bindings.
Canonical77/0, the complete below64 count/width native matrix with four
patterns in normal/debug-counter builds, and lint/formats pass. Five controls
pass1 equivalent1134/0 and4 semantic rejections1133/1;189 identities/945
case-input hashes reconcile and3 genuine records are retained. No full966
controls/native188 tests or performance replay. Real field producers,
overflow emission and Pending ownership remain open.

The following overflow subtheorem must partition all valid buffered/field
widths0..64 whose sum is64..128 into the first64 emitted bits and the exact
retained suffix. Include zero-count/full-width and already-full-register
boundaries rather than assuming them away. Preserve the existing mutation
order relative to Pending capacity failure. If an internal-state witness
contradicts the intended domain, record it separately from public reachability.

The actual overflow prefix/serializer/suffix producers now qualify2548/d644
at1138/0 with175 bindings. Canonical81/0,41 native encoder tests,2 overflow
tests in release/debug-counter builds, public priming regressions and
lint/formats pass. Eight controls pass2 equivalent1138/0 and6 semantic
rejections1137/1;192 identities/1536 case hashes reconcile and3 genuine records
are retained. The complete0..64-width domain includes both empty and full
registers. No full974-control/native190-test or performance replay. Pending
ownership, complete enclosing methods and actual field-producer bounds remain
separate obligations.

The next field producer is the actual BFINAL/BTYPE header from RFC1951 3.2.3:
derive its three low-first bits and clean upper bits from the real `BlockType`
variants and final-block flag. The wire model must use the named RFC cases,
not merely repeat the implementation's enum-discriminant cast. Connect that
producer to the checked register append/overflow paths before extending to
token and Huffman-tree fields.

The actual enum/header producer now qualifies0192/6bd0 at1143/0 with176
bindings. Canonical86/0, native all-six-tags/every-register-boundary emission
coverage and lint/formats pass. Eight controls pass2 equivalent1143/0,
4 code-only1142/1 and2 model/paired1141/2 rejections;196 identities/1568
hashes/118 unchanged proof hashes across2 pairs reconcile, with3 genuine
records retained. The independent RFC tag theorem rejects the paired reserved
tag0/1. No full982-control/native191-test or performance replay. Next close
the actual field-length dispatch and caller-derived append/overflow premises.

Close the actual `send_bits` dispatch next: from the real field length and
clean incoming register, prove the exact below64/full-word decision and
derive the append/merge preconditions rather than passing a pre-normalized
total as a premise. On overflow, preserve the pre-Pending-write word mutation
and return the exact first octet group plus total; commit the retained suffix
only after Pending accepts those bytes. Specify the temporarily dirty
pre-emission register honestly instead of claiming rollback/cleanliness on
capacity failure.

The actual dispatch join now qualifies2501/da68 at1144/0 with177 bindings.
Canonical87/0, all42 encoder tests in normal/debug-counter builds and
lint/formats pass. Seven controls pass2 equivalent1144/0 and5 semantic
rejections1143/1;197 identities/1379 case hashes reconcile and3 genuine records
are retained. No full989-control/native191-test or performance replay.
The pre-emission partial state and post-write suffix commit remain distinct;
Pending ownership and the complete enclosing method are still open.

Pending metadata must satisfy `out + pending <= capacity` and
`pending == 0 ==> out == 0`. Establish this at construction and reset, then
preserve it through append, advance and rewind with exact logical-segment
accounting. A reset must reclaim the complete physical capacity while leaving
the allocation/bytes unchanged. Raw storage ownership and initialization
remain separate from this metadata invariant.

The actual Pending reset, remaining-capacity, advance, rewind and append-range
helpers now qualify jointly with the encoder codeword foundations at1165/0
with184 production bindings (05e4/d28d). Eighteen controls pass:5 equivalent
1165/0,12 incorrect1164/1 and1 model1163/2. All209 source identities,
3762 case-input hashes and122 unchanged independent proof hashes across2
paired cases reconcile; three genuine evidence records are retained.
The physical copy, initialized-byte ownership and whole Pending/BitWriter
caller induction are not proved by these metadata results.

The next field-source theorem follows RFC1951 3.1.1: Huffman codewords are
transmitted most-significant bit first, unlike ordinary integer fields.
Connect the actual `gen_codes` reversal to that order and to the bit writer's
clean-field premise. Then establish the canonical histogram recurrence and
per-length cursor bounds from the actual tree producer. A reversal lemma
alone does not establish a valid canonical tree, symbol coverage or roundtrip.

The pinned verifier does not support the original `u16::reverse_bits` call.
The actual `gen_codes` now calls explicit checked bit swaps, following the
existing decoder-reversal pattern rather than adding an assumed intrinsic
contract. It also calls the checked first-code recurrence, with complete
histogram premises and overflow bounds derived from the existing canonical
code-space model. The original per-symbol cursor increment is preserved.
All65536 input words at widths1..15 match the original intrinsic; native47
encoder tests pass in normal/debug-counter builds, including RFC fixed-code
ranges and complete uniform trees at every width. Public priming/reset
regressions pass in debug/release. Eight focused code-generation controls
pass2 equivalent13/0,5 implementation12/1 and1 model11/2 rejection.
The209-input/184-binding root is now qualified jointly with Pending metadata
at1165/0 as described above. No full1007-control or performance replay is
claimed. Whole tree construction remains open.

The next caller theorem must assign every nonzero-length symbol its canonical
code in symbol order, derive each cursor increment's bound from the actual
histogram, preserve every length and every unused/tail entry, and establish
the clean-field/wire-order predicate for subsequent emission. Keep the existing
`Value` layout and native debug-log order. Treat diagnostic logging separately
from the functional proof, and retain tree-construction/histogram validity as
an explicit remaining producer obligation rather than assuming it globally.

That actual assignment loop is now shared by Cargo and Verus. Its focused
proof and code-generation dependencies pass19/0; an independent interpretation
theorem recovers the canonical numeric code from each assigned wire sequence.
The checked contract covers the RFC alphabet bound `max_code < 288` and valid,
complete histograms, preserving all lengths, zero-length nodes and the tail.
Native48 encoder tests pass normally and with `ZLIB_DEBUG`; public priming/reset
regressions pass in debug/release and lint passes. Large synthetic uniform-tree
tests additionally stress native behavior outside the RFC alphabet bound.
The assignment tranche now qualifies2216/5d39 at1171/0 with185 bindings.
Nine controls pass2 equivalent1171/0,6 incorrect1170/1 and1 model1169/2.
All214 identities/1926 case hashes and124 unchanged proof hashes across2 pairs
reconcile; three genuine evidence records are retained.
Next derive its histogram/length premises from actual tree construction.

Begin that producer chain with the actual `Heap::initialize` loop: prove exact
nonzero-frequency selection, increasing source-symbol order and maximum symbol,
while preserving frequencies and untouched storage. The isolated candidate and
independent interpretation pass6/0; standalone native pattern/boundary checks
pass. The actual caller now uses this shared helper, and live focus with the
shared `Value` passes7/0. Native50 encoder tests, public reset/prime regressions
and lint pass. The initial218-input/186-binding continuation was focused-only;
its subsequent joint qualification with sifting is recorded below.
Selection is not heap ordering: retain sifting, forced leaves, parent building,
frequency/depth bounds and length balancing as explicit subsequent obligations.

Actual sifting is now connected: combined heap focus22/0 proves exact active
inventory/frame, valid accesses, termination and frequency/depth ordering.
Independent root-minimum interpretation supports the next removal caller.
Native52 encoder tests, public regressions, corpus comparisons against zlib-ng
and lint pass. Joint222-input/188-binding qualification35d7/e146 passes1192/0.
All21 controls pass:4 equivalent1192/0,15 incorrect1191/1 and2 incorrect1190/2.
All222 identities/4662 case hashes and256 unchanged proof hashes across4 pairs
reconcile; three genuine records are retained. This is not a complete
tree-construction theorem.

The minimum-removal candidate passes3/0. For the merge loop, establish a
conserved total frequency and Fibonacci lower bounds: each active node of
depth `d` has frequency at least `F(d+2)`, and every other active node has
frequency at least `F(d+1)`. Selecting the two minima preserves these bounds
when their parent is added. Since `F(25)=75025`, a total fitting `u16` bounds
depth by22, sufficient for the actual `u8` increment. Conditional depth/removal
foundations pass8/0; the actual forest invariant and call-site connection remain
open. Retain forced leaves, parent topology/order and length balancing next.

The isolated foundations now also establish positive-leaf initialization,
mass/depth preservation under permutation and two-minimum merging. A shared
parent-write candidate derives overflow bounds and exact parent/field frames
without changing `Ord::max`. Combined removal/parent/forest focus17/0 and two
standalone native boundary tests pass. Actual minimum removal and the parent
writes are now connected through the shared helpers; integrated dependency
focus passes39/0 and54 native encoder tests pass normally/with debug counters,
plus lint and three zlib-ng corpus comparisons. The228-input/190-binding
continuation now qualifies1210/0:15 focused controls pass3 equivalent
18/0,11 incorrect17/1 and1 model16/2, including independent parent-depth growth
under joint model/code mutation. Fresh acceptance06fc passes1210/0; all15
full-kernel controls at e080 pass3 equivalent1210/0,11 incorrect1209/1 and1
model1208/2. All228 identities/3420 case hashes/132 unchanged proof hashes
across2 pairs reconcile; three genuine records are retained.

Actual-node projection now has eleven isolated, unregistered checked bridges:
removal/permutation, positive-leaf initialization, parent bounds, two-minimum
selection after real removal, and the actual parent-write projection.
Unique/fresh nodes and post-parent sift readiness are established. The actual
single-iteration extraction composes these and the qualified callees, derives
their premises and preserves mass/forest/order/frames; combined focus12/0 and
two standalone native tests pass debug/optimized before integration.

The actual merge iteration and whole heap-collapse loop are now native-called
and registered. Dependency focus56/0 proves exact root/count/archive position,
conserved frequency, bounded depth, termination and frames under explicit
initial heap/forest/storage premises. Native57 encoder tests pass normally/
with debug counters, plus three zlib-ng corpus comparisons, public reset/prime
debug/release regressions and lint. The234-input/192-binding continuation
qualifies1db0/f051 at1226/0:19 controls pass3 equivalent1226/0,15 incorrect1225/1
and1 paired1224/2. All234 identities/4446 case hashes/136 unchanged proof hashes
across2 pairs reconcile; three genuine records are retained. An exact projection
interpretation lemma resolved a model-control resource failure without raising
budgets. That snapshot qualifies1226/0.
Next close initial/forced-leaf accounting and mass premises, archived
parent-before-child topology, and then actual length balancing/histogram
production. Numeric loop correctness is not complete tree/RFC correctness.

The actual loop now carries archive topology and exactly-two-child induction:
20/0 focused checks include independent concrete-child and bounded-path witnesses,
exact original-leaf/generated-parent inventory and the actual final root store.
The57 encoder tests pass with stronger graph assertions. All22 focused controls
pass at1730. Fresh acceptance293f qualifies1245/0 with193 bindings on239 inputs;
all22 full controls at436f pass4 equivalent1245/0,13 incorrect1244/1,
3 incorrect1243/2 and2 incorrect1242/3. All239 identities/5258 case hashes and
140 unchanged proof hashes across2 paired cases reconcile; three genuine
records are retained. The audit now reconstructs frozen edits to recognize
paired mutations within one file, without weakening provenance checks.
Unregistered preparation candidates pass9/0: bottom-up ordering, dummy insertion,
mutable-prefix initialization and exact initial mass/forest interpretation.
Four standalone native tests pass debug/optimized. Compose preparation at the
actual caller next; State cost/accounting and histogram producers remain open.
Unregistered length-producer candidates pass11/0 and2 native tests in both modes.
They establish safe parent-pointer-to-length reuse and clamped distance
interpretation; connect them to `gen_bitlen` without assuming State cost bounds.
The exact padding-cost caller passes2/0 and1 native test in both modes.
Balancing candidates pass20/0 and2 native tests, deriving termination and the
canonical complete-prefix predicate from explicit overflow/weight premises.
Tree-weight/histogram/increment candidates pass35/0. Actual binary parent links
and exact archive inventory imply twice-excess overflow and the shorter-code
weight budget; exact leaf-histogram semantics transfer those facts to buckets.
The actual checked bucket increment, histogram advancement and exclusion of
internal archived nodes are proved; two native integration tests pass in both
modes. Combined focus over all19 current candidate modules passes77/0. These
candidates are not yet used by live `gen_bitlen`. Next compose its real first-pass
caller, descriptor/cardinality bounds, costs and final length reassignment;
do not treat the histogram premise as an already established producer result.

The next unregistered first-pass extraction now produces that histogram and
exact overflow while retaining the original cost-update order. Five entry
lemmas derive the native increment bound from archive uniqueness; the executing
pass proves exact dynamic/static costs under explicit table and incoming
counter-headroom premises. All24 candidate modules pass combined86/0; two
native integration tests pass debug/optimized with Clippy. Derive those entry
premises at the real State caller, compose the balanced histogram, then prove
final reassignment and integrate the validated same-source helpers. All seven
first-pass controls now pass atf54c with251 frozen inputs per case.

The actual `gen_bitlen` now uses the checked first pass and balancing loop:
live focus75/0, native63 encoder tests normally/with debug counters, three
zlib-ng comparisons, public reset/prime debug/release tests and lint pass.
The expanded258-input/199-binding root qualifies dd1c/7fd0 at1320/0.
All20 full controls pass:6 equivalent1320/0,11 incorrect1319/1,
1 incorrect1318/2 and2 incorrect1317/3. The audit reconciles258 identities,
5160 case hashes and304 unchanged proof hashes across4 pairs, with three
genuine records retained. Three separate readiness lemmas pass3/0,
deriving balancing entry premises and the no-overflow complete-prefix case.
An unregistered executing dispatch/first-pass/balancing pipeline now consumes
those lemmas. The expanded readiness/pipeline/reassignment focus passes30/0.
The final-loop candidate derives safe reverse scanning, exact assigned
histogram, untouched-node/frequency frames and mathematical cost conservation.
Descending-rank semantics connect each selected leaf to its target bucket.
The actual first-pass cost now derives the lower counter bound needed by
reassignment subtractions. Changed-length native `u16` products and State
addition headroom remain explicit entry premises, not facts derived for every
real constructor. Three pipeline/
dispatch and seven scan/reassignment native tests pass debug/optimized.
Both helpers are now called by the real `gen_bitlen`. Integrated focus105/0,
73 native encoder tests normally/with debug counters, lint, corpus comparisons
and public regressions pass. Fresh9b31/6c81 qualifies1350/0 with204 bindings
on271 inputs. All12 full controls pass3 equivalent1350/0,7 incorrect1349/1
and2 incorrect1347/3;271 identities/3252 case hashes/158 unchanged proof hashes
across2 pairs reconcile, with three genuine records retained.
Nine unregistered canonical-readiness lemmas connect the archived histogram
to symbol-indexed counts, preserve unused zero lengths, derive active length
bounds and compose both length-generation paths. Nine further unregistered
lemmas establish minimum-removal/parent-replacement frequency ordering,
archive/frontier preservation and sibling parent-frequency sums. They prove
original path-length products fit `u16`, including clamping/non-increasing
reassignment, under those invariants. Their combined focus with the preparation
dependency passes26/0, and four frozen model controls pass. Three strengthened
native merge tests check those properties in both configurations.
The actual merge/constructor now carries those invariants and exports
root-distance times frequency bounded by the root frequency. Its unchanged
entry domain is retained. Focus16/0 and all six focused controls pass;
fresh86be/3727 qualifies1364/0 with204 bindings,273 source identities and1638
case-input hashes. Six full controls pass2 equivalent1364/0,1 incorrect1363/1,
1 incorrect1361/3 and2 incorrect1362/2; three genuine records are retained.
Three native merge regressions pass in both configurations, with lint/formats.
Next compose actual heap preparation, derive State budgets and
length-increasing product bounds, and integrate the canonical caller join
before encoder closure.

Actual heap preparation is now integrated and qualified35a2/2bf0 at1379/0
with209 production bindings. The original loop-budget failure was resolved
with explicit isolated-loop invariants and reused forest lemmas, without a
budget increase or weaker contract. Focus31/0 and76 native encoder tests in
both configurations pass, with lint, corpus comparisons and public regressions.
Eight full controls pass2 equivalent1379/0,5 incorrect1378/1 and1 paired1376/3;
284 identities/2272 case hashes/164 unchanged proof hashes across2 pairs
reconcile. Three genuine records are retained.

Raw-frequency-to-archive composition passes candidate5/0; independent
canonical-readiness remains9/0. The actual length pipeline now derives the
strict short-prefix Kraft premise from its overflowing tree, preserves
buckets1..6 through15-bit balancing, and uses archive rank/frequency order
with Fibonacci ancestor growth to bound every15-bit reassignment product.
The integrated dependency focus passes52/0; five focused semantic controls
pass2 equivalents52/0,2 incorrect50/2 and1 paired49/3. Native pipeline tests
pass2/2 in normal/debug-counter configurations, with lint/formats.
Freshf71a/ee3c qualification passes1401/0 with209 production bindings:
2 equivalent1401/0 and incorrect1397/4,1399/2,1398/3 controls;288 identities,
1440 case hashes and172 unchanged paired proof hashes reconcile.
The7-bit alphabet still needs its actual scan-generated frequency budget.
Next integrate raw heap construction, then connect generated/reassigned lengths
to the canonical assignment caller. State counter budgets remain explicit
producer obligations, not supplied-success assumptions.

The subsequent actual raw-frequency-to-canonical chain is now integrated:
`build_tree` calls `tree_build`, through checked heap construction,
`length_complete`, `tree_finish` and canonical assignment. Qualifications
progress through1406/0,1424/0 and1429/0. Zero-frequency reset and paired-alphabet
scan then qualify1439/0 with217 bindings at a8bc/b1fe:2 equivalent1439/0 and4
incorrect1438/1 controls,301 source identities and1806 case-input hashes.
There are no paired controls in this bounds-only tranche. The two scans produce
total frequency mass at most316, establishing safe7-bit products; reset
preserves lengths and unused frequencies. State control-flow/cost-budget joins
and exact run serialization remain open. The shared classifier is now used by
the actual scanner and emitter. Scanner sequence expansion and exact frequency
histograms, including two-alphabet composition, pass23/0 focused checks. Six
semantic controls and84 native encoder tests both configurations pass, including
direct wire/scan-histogram comparisons. Fresh3782/c71d qualifies1452/0 with219
bindings:3 equivalent1452/0,6 incorrect1451/1 and1 paired1450/2 controls;305
identities/3050 case hashes/184 unchanged paired proof hashes reconcile.
Next close deterministic scanner/emitter
sequence identity and actual bitstream composition, then State entry budgets.
The cursor/schedule continuation first passes9/0 independently, then integrates
into actual scanner/emitter calls. Combined focus32/0 proves bounded next-run
selection, unique boundaries/schedules, prefix extension/roundtrip and the
scanner's complete canonical schedule. Native85 encoder tests both configs,
seven release tree tests, reference comparisons and lint pass. Twelve focused
controls pass4 equivalent32/0,5 incorrect31/1 and3 incorrect30/2. Fresh
unrestricted acceptance reaches1461/0 with220 bindings; twelve full controls
pass4 equivalent1461/0,5 incorrect1460/1 and3 incorrect1459/2. All309 identities,
3708 case hashes and372 unchanged paired proof hashes reconcile, with three
genuine records retained. Emitter bitstream composition remains open.
The next tally producer now supplies actual block initialization and frequency
updates. Focus7/0 and87 native encoder tests both configs pass. It produces
initial EOB-only mass and proves that a non-EOB data symbol removes the literal
tree's dummy debit. Six focused controls passed outside1461. Next connect
SymBuf/token-ledger induction and derive distance/code-length debit funding and
upper counter budgets; do not assume successful tree-entry budgets.

### Stage4: current critical path

The constructor foundations are no longer the next implementation task.
The general constructor and native fixed-array adapters have checked kernel
proofs, and full kernel qualification is complete at835/628 onbf63.
The subsequent counted-resumption source qualifies fresh836/0 and all six
affected controls; the historical full result is not transferred.
The real decoder-state and physical reader joins remain outstanding.

| Action | Exact remaining obligation | Position |
|---|---|---|
| Qualify the constructor/header kernel source | Complete full inventory and exact-source/paired-proof audit; preserve genuine records | **Done atbf63835/628**:153 equivalents/475 intended rejections;96 live/acceptance/frozen/baseline identities,60288 case hashes and1260 unchanged independent proof hashes in45 pairs reconcile. Genuine full controls/source records retained hash-identically; genuinebf63 acceptance retained and identity rechecked. Failed3b06/d405 runs remain preserved/unqualified. This closes kernel qualification, not actual State/pointer establishment |
| Close reader-state preservation | Derive clean counted buffers across bounded fills, consumption and the actual header register path; then join `BitReader` pointer provenance, empty/nonempty slices, cursor bounds and input replacement to kernel contracts | Header exports qualify820/594; fill820/12; native fast-entry fix/budget821/9; count/alphabet/header exports qualify fa74821/16; priming/bound induction qualify a40b831/6; actual reset producer qualifies f0fa833/3 at5610 with96 identities/288 case hashes and genuine records retained; State/pointer joins open |
| Validate native synchronization boundaries | Preserve the public input and accounting contracts across supported streaming states | Native149, FFI21/1 ignored, release3, qualified lint and formatting pass. Detailed boundary investigations and reproduction artifacts are retained locally and excluded from this checkpoint; native pointer/State proof remains open |
| Prove the actual header phase invariant | `LenLens`: valid counts and wire prefix through `have`; `CodeLens`: valid counts, decoded prefix, root-cell bounds, `Codes::Codes` selector and a stable nineteen-length alphabet witness despite scratch-array overwrites | **Kernel transition qualified:** production State/BitReader use shared `header_phase::read_header_phase`; focused two-module4/0 and fresh3a68839/0 with112 production bindings pass. All12 affected controlse5ed pass:4 equivalents/8 intended rejections;98 identities/1176 case hashes reconcile and3 genuine records are retained hash-identically. Targeted split/retry/frame tests and public dynamic-header/sync suites pass. Thin native Mode/selector persistence, reset/copy and pointer ownership remain open |
| Join local native header mode and table selection | Reconstruct the phase from real metadata, apply every returned header step to actual count/selector/root/used fields and native Mode, and retain phase/storage/reader guarantees with exact suspend/error/completion routing | **Qualified:** actual State/BitReader call safe `header_state::read_header_state`; function focus1/0 and two-module11/0 pass. Fresh46ab passes847/0 with116 bindings. All10 selected controls5124 pass:3 equivalents/7 intended rejections;99 identities/990 case hashes reconcile and3 genuine records are retained hash-identically. Native21 targeted header tests, public4+3 tests and lint/formats pass; no full650 replay. Persisted dispatch exits, reset/copy and physical pointer ownership remain separate open joins |
| Persist header suspension and reset metadata | At each NeedInput return establish the phase invariant over actual saved `self.mode`; preserve saved mode on other outcomes; establish Head/Fixed/zero metadata at reset without assuming cleared scratch | **Qualified:** shared `read_header_state` performs the actual saved-mode store and native `reset_keep` calls checked `reset_header_state`. Function focus1/0, fresh module focus9/0 and unrestricted70ee848/0 with117 bindings pass. All8 selected controls5dd4 pass:2 equivalents/6 intended rejections;99 identities/792 case hashes reconcile and3 genuine records are retained hash-identically. Native22 targeted header tests, public4+3 and lint/formats pass; no full657 replay. General normal/error dispatch exits, full reset/copy and physical ownership remain open |
| Join count-aware CodeLens resumption | Carry separate actual `nlen`/`ndist` through the reader; derive combined<=316, completion/EOB/constructor premises, partial storage frames and independent header semantics | **Kernel join qualified:** production State/BitReader call `dynamic_resume::resume_dynamic_header`; freshfcb1836/0 and all6 controls ataeb1 pass:2 equivalents/4 intended rejections.97 identities/582 case hashes reconcile; all3 genuine records retained hash-identically. Native150/FFI21 plus1 ignored/lint/formats pass. Full State establishment of the input phase premises remains open |
| Discharge real constructor-entry premises | From actual completion derive `have == nlen + ndist <= 316`, nonzero EOB, all combined lengths <=15, both native slice extents and fixed-array/workspace premises; preserve exact failure/storage frames | **Qualified local composition:** actual shared `header_tables::read_header_and_tables` derives the completed-adapter preconditions and installs both results through `install_header_tables`, without accepted-tree assumptions. Module focus6/0 and fresh4ea4854/0 with121 production bindings pass. All8 selected controls at `dcdbea` pass:2 equivalent854/0 and6 intended853/1;101 identities/808 case hashes reconcile and3 genuine records are retained hash-identically. Native23 targeted header tests, public4+3 and lint/formats pass. Exact literal-first failures, partial metadata, intermediate workspace and Len_/Len/Dist/used-sum success are specified; no full665 replay. Physical State/reader entry establishment remains open |
| Export the complete wire-to-installed-tree relation | Connect the native phase transitions and parsed length sequences to consumed RFC header bits across suspension, then carry that relation through both installed constructor results | **Per-call composition qualified:** the actual phase reader, native mode routing and installation export the independent wire relation, including parser-to-constructor workspace identity. Focus18/0 and fresha4da854/0 with121 bindings pass. All8 selected controlscadc pass:2 equivalent854/0 and6 intended853/1;102 identities/816 hashes reconcile and3 genuine records are retained. Native23/public4+3 and qualified lint/formats pass. Cross-call public streaming induction and physical entry ownership remain open; the pinned zlib count profile remains explicit |
| Extend the actual decoder transition proof | Join literal/length and distance decoding, invalid/reserved operations, overlapping match/history copies, block transitions, partial output/input and progress | **Root and child consumers qualified:** root1b6c860/8 and child0b5a866/10 have exact-source audits and genuine retained records. The actual three child loops preserve first-ready loading, root prefix, cache/stream state, branch predicates and drop/back/error routing. Child controls c241 pass3 equivalents/7 intended rejections;108 identities/1080 hashes reconcile. Native160/public4+3 and qualified lint/formats pass. Earlier7e3e resource-only rejection remains unqualified. Combined symbol consumption, interpretation, output/history and progress remain open |
| Compose root and child symbol reads | Establish combined readiness from actual fixed/dynamic producers, exact two-stage suspension and bit contribution, canonical selected leaf and total refill bound in the real slow decoder callers | **Qualified:** actual three call sites use shared `payload_symbol::read_symbol`; canonical56/0 then10/0 and fresh9acb876/0 with124 bindings pass. Nine0aa5 controls pass3 equivalents/6 intended rejections;111 identities/999 hashes/62 unchanged proof hashes in two pairs reconcile, with3 genuine records retained. Native161/public4+3 and qualified lint/formats pass. No full698 replay |
| Consume the decoded symbol and connect it to source bits | Execute the real register drop, prove exact raw/cache/stream state, connect canonical leaves to the source prefix and full symbol length, then interpret native payload modes/errors | **Qualified:** all three real slow sites use checked read-and-consume; canonical2/0 and freshb70c878/0 with125 bindings pass. Eight51cd controls pass3 equivalent878/0 and5 semantic877/1;114 identities/912 hashes/64 unchanged proof hashes in two pairs reconcile, with3 genuine records retained. Native162/public4+3 and qualified lint/formats pass. No full706 replay; invalid-hole rejection remains separate |
| Interpret native payload symbols | Relate literal/length/EOB/reserved and distance branches to canonical source symbols, preserving metadata, suspension and error priority | **Qualified jointly with length extras:** fresh233f903/0 with130 bindings and all17 selected5d88 controls pass6 equivalent903/0 and11 semantic902/1;121 identities/2057 hashes/136 unchanged proof hashes in four pairs reconcile and3 genuine records are retained. Earlier0998 and source-drifted7fe7/ae71 remain unqualified. Complete distance read/state composition remains separate |
| Complete length extra bits | Read the physical field without partial drops, establish entry bounds from the literal producer, preserve suspended metadata and derive RFC length/next-distance bounds | **Qualified:** both LenExt sites use the checked helper. Isolated12/0 and combined canonical25/0 pass; exact raw/cache/stream frames, length3..258 and next-distance `back`<=20 are proved. Native166/public4+3+2 and qualified lint/formats pass. Joint233f903/0 and17-control5d88 qualification has a complete121-input live audit and genuine records. No full723 replay |
| Establish public match-position accounting | Preserve the public current-code bit count on both normal and resumed distance paths | Two public regressions pass. Detailed findings and the main-based PR recipe remain in local, uncommitted reports; full formal mark/State accounting remains open |
| Compose the actual distance read and state transition | Join the real read/drop, complete bit-counter update and metadata classification, with exact suspension and canonical source-width accounting | **Qualified:** both native sites use the shared helper; canonical2/0 and paired B07 reintroduction1/1 pass. Freshabb5905/0 with131 bindings and eighta5b3 controls pass3 equivalents/5 semantic rejections;124 identities/992 hashes/70 unchanged proof hashes in two pairs reconcile, with3 genuine records retained. Native167/public4+3+2 and qualified lint/formats pass. No full731 replay; general State/mark induction remains open |
| Complete distance extra bits and match entry | Derive field-reader entry bounds, decode the physical extra field, establish RFC distance bounds and preserve the configured maximum-distance policy/error timing | **Qualified:** both DistExt branches call the checked helper; canonical9/0 and fresh617e914/0 with132 bindings pass. Nine997c controls pass3 equivalents/6 semantic rejections;127 identities/1143 hashes/72 unchanged proof hashes in two pairs reconcile, with3 genuine records retained. Native168/public4+3+2 and qualified lint/formats pass. No full740 replay; strict checking remains disabled, without a zlib-wrapper window-compliance or history-copy claim |
| Plan actual match-copy segments | Select window/current-output regions with exact exhaustion/error priority, valid physical ranges, bounded progress and chronological source identity | **Qualified:** both Match branches use the checked planner. Canonical7/0 and freshaa1a921/0 with133 bindings pass; nine8adc controls pass3 equivalents/6 semantic rejections. All131 identities/1179 hashes/74 unchanged proof hashes in two pairs reconcile, with3 genuine records retained. Native169/public4+3+2+1 and qualified lint/formats pass. Independent112-byte fixture covers wraparound, window-to-output transition and partial resumption. No full749 replay; Window/Writer ownership, byte-copy/backends and global state induction remain open |
| Append the actual literal byte | Bind the physical MaybeUninit write and filled counter to initialized output-prefix extension, exact unchanged storage and the canonical decoded literal | **Qualified:** actual Writer::push uses the shared helper; canonical4/0 and fresh60a8925/0 with134 bindings pass. Nineb523 controls pass3 equivalents/6 semantic rejections;135 identities/1215 hashes/114 unchanged proof hashes in three pairs reconcile, with3 genuine records retained. Native170/public4+3+2+1 plus qualified lint/formats pass. No full758 replay. Uses pinned vstd MaybeUninit contracts without project admissions. Raw ownership, capacity establishment and complete cross-call state/output composition remain open |
| Execute scalar forward matches | Prove actual overlapping cell copies, initialized output extension, exact prefix/tail and independent RFC backreference recurrence | **Qualified:** both Writer forward loops call the checked helper; canonical6/0 and fresh1078931/0 with135 bindings pass. Ten9381 controls pass3 equivalent931/0,5 semantic930/1 and paired927/4 plus928/3. All138 identities/1380 hashes/117 unchanged proof hashes across three pairs reconcile, with3 genuine records retained. Native171/public4+3+2+1 and qualified lint/formats pass. An unchanged-state continue is rejected specifically by the decreases obligation. No full768 replay. Single-byte fill, chunk/vector paths and physical caller establishment remain separate |
| Execute the nonoverlap match fallback | Connect the actual copy_within operation and selected source/destination to RFC backreferences, initialized output and exact storage frames | **Qualified:** actual Writer fallback uses the shared helper; canonical3/0 and fresh3648934/0 with136 bindings pass. Nine8b0f controls pass3 equivalent934/0,4 semantic933/1 and paired929/5 plus931/3. All140 identities/1260 hashes/120 unchanged proof hashes across three pairs reconcile;3 genuine records retained. Native172/public4+3+2+1 and qualified lint/formats pass. Includes planner-entry bounds and pinned upstream copy_within semantics; no full775 replay |
| Execute borrowed-slice output copies | Bind the actual ordinary/window-fallback copy_from_slice body to exact source bytes, storage frames, initialization and circular-history correspondence | **Qualified:** both Writer sites call the shared helper; canonical4/0 and fresh95af938/0 with137 bindings pass. Nine1e57 controls pass3 equivalent938/0,4 semantic937/1 and2 paired936/2. All143 identities/1287 hashes/123 unchanged proof hashes across three pairs reconcile;3 genuine records retained. Native173/public4+3+2+1 and qualified lint/formats pass. Initial6439/e422 remains unqualified; checked concatenation associativity repairs the equivalent-control failure without changing the model or executable. No full784 replay; raw conversion, physical ownership and caller metadata establishment remain open |
| Preserve actual window append metadata | Derive split bounds, exact retained-byte count and circular cursor, including empty input, exact end, wrap and full replacement | **Qualified append kernels:** actual Window::extend calls three shared helpers; canonical7/0 and fresh693e945/0 with140 bindings pass. Elevena44a controls pass3 equivalent945/0,6 semantic944/1 and2 paired942/3. All147 identities/1617 hashes/126 unchanged proof hashes across three pairs reconcile;3 genuine records retained. Five targeted window tests, public match1 and qualified lint/formats pass. No full795 replay. Incoming constructor/reset/setter invariants, byte history and physical ownership remain separate |
| Join actual unchecksummed window byte history | Bind the three native region copies and metadata results to exact chronological suffix history, preserving padding | **Qualified local composition:** canonical5/0 and fresh371f950/0 with141 bindings pass. Ten7f51 controls pass3 equivalent950/0,5 semantic949/1 and paired946/4 plus947/3. All150 identities/1500 hashes/129 unchanged proof hashes across three pairs reconcile;3 genuine records retained. Six named window tests/public match1 and qualified lint/formats pass. No full805 replay. Constructor/raw wrapper induction and checksum-copy backends remain open |
| Compose borrowed-copy output accounting | Execute the physical copy and filled increment together, preserving the exact reported initialized prefix and storage frames | **Qualified:** both actual Writer callers use the shared append helper; canonical and equivalent-source focus each pass1/0. Freshe016951/0 with142 bindings and ninec151 controls pass3 equivalent951/0,4 semantic950/1 and paired948/3 plus949/2. All151 identities/1359 hashes/129 unchanged proof hashes across three pairs reconcile;3 genuine records retained. Targeted ordinary/fallback/empty/chunk accounting and public match regressions plus qualified lint/formats pass. Initialfdb4/9729 remains unqualified; checked extensionality repairs its equivalent-control failure. No full811 replay; raw entry and other copy backends remain open |
| Execute composed unchecksummed window append | Join actual byte copies, split/full/partial metadata and chronological history in one executing safe-slice body | **Qualified:** actual Window::extend calls the helper; canonical and equivalent-paired focus each pass1/0. Fresh7f3c952/0 with143 bindings and nine5e74 controls pass3 equivalent952/0,4 semantic951/1 and paired948/4 plus949/3. All152 identities/1368 hashes/129 unchanged proof hashes across three pairs reconcile;3 genuine records retained. Seven named native window tests/public match1 and qualified lint/formats pass. Initial5080/ba93 remains unqualified; local history subproofs repair equivalent-case resource exhaustion without increasing budgets. No full817 replay; raw entry and checksum backends remain open |
| Compose scalar match accounting and slice extent | Bind both real forward-copy sites to exact reported RFC output, preserve filled-before-copy order, and derive slice bounds from selected counts | **Qualified:** canonical3/0 and all11 focused controls pass. Fresh4023955/0 with145 bindings and eleven65b3 controls pass3 equivalent955/0,6 semantic954/1 and paired950/5 plus952/3. All154 identities/1694 hashes/132 unchanged proof hashes across three pairs reconcile;3 genuine records retained. Seven named Writer tests/public match1 and qualified lint/formats pass. Both actual extent expressions use the checked helper; the planner bridge retains explicit incoming capacity/slack premises. No full825 replay; physical entry, fill/chunk and nonoverlap counter composition remain open |
| Join partial-match state and RFC prefix induction | Execute remaining-length/mode updates in both Match branches and connect arbitrary window/output segments to the original RFC match prefix | **Qualified:** isolated/canonical6/0 and fresh56d6961/0 with146 bindings pass. Twelve5b47 controls pass4 equivalent961/0,4 semantic960/1 and paired954/7, two958/3 and959/2. All156 identities/1872 hashes/270 unchanged proof hashes across six pairs reconcile;3 genuine records retained. Public match1/mark2 and qualified lint/formats pass. Split and window-segment induction independently reject paired constant-source corruption0/1 each. No full831 replay; physical State/Writer entry, complete cross-call induction and remaining backends stay open |
| Execute distance-one fill and accounting | Replace unsupported slice fill in production with a terminating checked loop; compose exact RFC output, initialized prefix, storage frames and reported count at both real Writer sites | **Qualified:** canonical3/0 and all12 focused controls pass. Fresh2676964/0 with148 bindings and twelvee654 controls pass3 equivalent964/0,7 semantic963/1 and paired957/7 plus961/3. All157 identities/1884 hashes/135 unchanged proof hashes across three pairs reconcile;3 genuine records retained. Seven Writer tests/public match1+mark2 and qualified lint/formats pass. Native differential6993 cases and identical normalized48-line optimized x86_64 MSVC assembly support the deliberate production replacement; other-platform performance remains unvalidated. No full840 replay; raw entry and other backends remain open |
| Establish Window initialization/reset metadata | Bind real constructors and reset to valid empty metadata and derive empty chronological history independently of stored bytes | **Qualified:** canonical10/0 and10 focused controls pass. Fresh70a6967/0 with150 bindings and tene0e2 controls pass3 equivalent967/0,4 direct966/1, history-model963/4 and two paired962/5. All157 identities/1570 hashes/135 unchanged independent proof hashes across three pairs reconcile;3 genuine records retained. Eight Window tests/public match1+mark2 and qualified lint/formats pass, including wrapped reset/append without clearing storage. Initial71d8/9473 remains unqualified after a diagnostic-file mismatch; correcting the expected proof path changes neither mutation nor acceptance criteria. No full847 replay; unsafe setter, cloning, raw ownership and complete cross-call induction remain open |

The pinned verifier rejects the original slice `fill` operation as unsupported.
This is a tool-support boundary, not a library defect or semantic negative-control
result. Both actual Writer distance-one paths now use the qualified checked loop,
preserving counter-before-copy order. No local `assume_specification` or toolchain
change was added. Host code-generation comparison is not a timing benchmark or
a cross-platform performance claim.

The ordinary slice-copy obligation now covers the exact body shared by
`Writer::extend` and the non-chunk window fallback: copy the borrowed source
into the current output region, preserve both surrounding regions and extend
the initialized byte prefix. Compose that result with the established
window-origin/history relation. The raw byte-to-MaybeUninit slice conversion,
physical ownership and aliasing callback path remain separate obligations.
The next producer joins are actual Window history metadata and Writer output
accounting: establish the window invariant after each append/wrap/reset and
derive each copy helper's capacity/initialized-prefix premises from real
constructor and state transitions. Safe-slice helper proofs do not establish
raw ownership, callback aliasing, or the remaining chunk/vector implementations.

Window append metadata is now qualified through shared split/full/partial
helpers as recorded above.
The next byte-history join is the existing unchecksummed `copy_from_slice`
operations, starting with full replacement: retain exactly the newest window
capacity bytes, preserve padding and relate physical storage to chronological
history. Checksum-copy backends and physical ownership remain separate.
Integrated byte-copy/history proofs pass5/0, including full and partial/wrapped
chronological-history composition. Both history theorems inspect the copy
relation directly, without borrowing the separate frame theorem's postcondition.
Paired source/model corruption is rejected0/1 by each history theorem.

The qualified Writer accounting join composes the existing borrowed-slice copy
with its actual filled-counter increment. Require exact reported-prefix
length, capacity preservation, initialized-byte append and unchanged storage
outside the output region. Chunk/callback counter paths and raw entry
establishment remain separate; this is not just an isolated addition lemma.
Both native borrowed-copy callers now execute the composition. The existing
chunk branch retains its original increment inside that branch; its ordinary
and empty-copy accounting is regression-tested without an exact chunk-tail
frame claim. A shortened reported count is rejected despite correctly copied bytes.

The qualified executing Window append composition combines the byte-copy
and metadata helpers, exporting chronological history, retained count, cursor
and padding in one actual call. Native dispatch uses that body when checksum
updating is disabled; checksum operations and their ordering are preserved.
Zero/full/partial/wrapped windows and next==size entry are covered. Omitting
the wrapped copy fails at the history theorem's copy-relation premise.
Actual constructor/reset metadata now uses qualified producers, with an
independent empty-history theorem and a wrapped-reset/append native regression.
The next state-establishment obligations are unsafe setter/cloning entries,
physical ownership and cross-call induction; checksum-copy and other output
backends remain separate. The callback decoder's partial `set_have` retains
cursor zero and uses unpadded capacity, so it needs a separate state/history
invariant rather than the ordinary append predicate.

Scalar forward matches now compose their real filled increment with physical
copying. The qualified match-resumption join connects remaining length/mode
changes to the RFC prefix after each window/current-output segment. Its six
checks include arbitrary split/overlap induction and mark accounting;
paired constant-source corruption is independently rejected0/1 by both the
split theorem and the window-segment theorem. Both actual Match branches use
the checked remaining-length/mode transition. Complete raw State and public
cross-call induction are still separate obligations.

Output-frame scope also needs independent compatibility review:
`Writer::copy_chunk_unchecked` intentionally permits up to N-1 additional
writes within supplied capacity. An exact literal-write tail frame does not
establish blanket untouched-tail behavior for chunk-copy backends. Resolve
the target theorem's unused-region wording before a whole-API claim.
A public-C-API witness now confirms the distinction: raw input
`73 74 72 06 22 00` produces exactly `ABCABC` and reports6 output bytes, yet
changes output-relative offsets6..34 within a patterned64-byte supplied region
on the current host. Sampled guards outside that region remain unchanged.
This is a counterexample to preservation of all unreported tail bytes, not a
newly classified library defect. The target is not silently weakened; independent
API compatibility review must settle the frame or require a runtime change.

The phase invariant must cover both local `mode` and persisted `self.mode`.
Early header NeedInput returns now perform checked persistence, and reset's
Head/Fixed/zero metadata stores have a checked producer. Normal/error dispatch
exits, whole-reset composition and state-copy restoration remain open.
The writer audit covers
`State::new`, `State::dispatch`, `reset_keep` and `copy` in
`zlib-rs\src\inflate.rs`. The callback decoder in `inflate\infback.rs` writes
the same scratch fields through a different path and remains a separate
unproved API boundary; it must not inherit an ordinary-inflate theorem by
assumption.

The constructor critical-path assurance is now complete at its frozen756d
source: all586 controls pass135 equivalents and451 intended rejections, with
95 source identities/55670 final hashes/1215 unchanged proof hashes in45 pairs
audited and three genuine records retained hash-identically.
The qualified reader-cache proposal has been integrated surgically into the
canonical root and actual header loops, preserving newer matcher corrections.
Fresh canonical5d1e820/0 checks96 inputs and106 production/294 proof bindings.
Native146/FFI19 passed+1 ignored, qualified lint and both formatters pass.
All36 promotion controls pass atf62e:10 equivalent820/0,21 incorrect819/1,
2 incorrect817/3,2 incorrect813/7 and1 incorrect812/8.
All96 source identities/3456 final hashes/112 unchanged proof hashes in four
pairs reconcile, and three genuine records are retained hash-identically.
95 non-control-harness inputs match isolated719e; the only delta preserves
the newer canonical link diagnostics. Full594 ata8d1 now passes139 equivalents
and455 intended rejections. All96 identities/57024 case hashes/1260 unchanged
proof hashes in45 pairs reconcile; three genuine full records are retained
hash-identically.820/594 at5d1e is the latest completed whole-inventory snapshot.
These joins still do not establish the actual State/raw-pointer
premises or the nineteen-length alphabet witness.

The next ordinary-reader producer join now adds only a conditional clean-cache
postcondition and checked proof calls to actual `buffer::fill_from_slice`,
covering success and exhaustion with unchanged capacity preconditions.
Function-focused development passes2/0 in11.13s; fresh dde3820/0 and native
gates pass, and all twelve selected controls/audit pass:4 equivalent820/0,
7 incorrect819/1,1 incorrect818/2;96 identities/1152 final hashes reconcile.
Three genuine records are retained hash-identically. No full596 replay
is started after this small change: cached/focused development and affected
controls form the inner loop; full replay is reserved for settled milestones.

For input replacement, `cached_suffix(word, count, pending)` alone depends on
the old unread bytes. A clean counted buffer, expressed using an empty pending
suffix, can support arbitrary new pending input without that dependency.
The bounded exact-fill/consume and register-path induction is being developed
at `verus\target\reader-state-candidate-a5b7f13d8f9449af819471c85cadf345`.
This copy starts from95 hash-checked216b inputs; only its proof root and new
proof module initially differ. The six new lemmas now pass development820/0;
one missing adjacent-step instantiation was repaired explicitly. Proposed
binding and control changes are held inside that copy. Fresh unrestricted
candidate820/0 at `acceptance-reader-cache-5725f3d16f9d43d9b21c56204bdf7a50`
checks96 inputs and106 production/294 proof bindings. All four focused
controls pass at6883:2 equivalent820/0,1 incorrect817/3 and1 incorrect819/1.
All96 identities/384 final hashes reconcile; retained records are hash-identical.
All96 archived proposal inputs match their recorded hashes, and all34 production
files match native-checked216b. Candidate preflight is590/659 anchors/45 pairs/
96 inputs. This is not canonical acceptance or a completed State/reader join.
Promotion waits for a completed current full586 replay and audit. The isolated
extension now applies cache-path induction on every actual symbols-loop exit
and exports arbitrary replacement-input compatibility, then derives a clean
final cache in the actual header wrapper. No initial-cleanliness precondition
is added. Fresh unrestricted extension acceptance passes820/0 at719e;
all ten focused controls pass atc7e2:5 equivalent820/0,2 incorrect819/1,
2 incorrect817/3 and1 incorrect813/7. Its preflight is594/663 anchors/45 pairs/
96 inputs. All96 identities/960 case hashes/56 unchanged proof hashes in two
pairs reconcile; the96 live/accepted/archive inputs match and the95 canonical
inputs remain frozen at8a92. Genuine records and both harness copies are
retained hash-identically, with a separate qualified extension source ZIP.
A checked ghost count-cast equality repairs the prior equivalent
export trigger instantiation failure; models, domains, mutations and budgets
are unchanged. Earlier5725/6883 evidence remains preserved and does not
qualify the extension.
The paired-repeat resource stop released the canonical freeze. Repeat-parser
prover isolation is under qualification; the cache proposal must rebase onto
the qualified repair before promotion.

Current repeat-parser isolation candidate passes fresh unrestricted814/0 at
`acceptance-8a9279244a4840d299472ae0a9d9e673`:95 inputs,106 production/
288 proof bindings. Full586 at2ebd stopped on the paired equivalent repeat-width
edit's resource-only813/1 in `read_repeat_extra`, with no qualified aggregate.
That function now uses the existing function-local prover-isolation pattern.
Runtime, models, domains, original mutations and solver budgets are unchanged.
The original paired pilot passes atad1e: equivalent814/0, incorrect807/7.
All95 identities/190 final hashes/54 unchanged proof hashes in two pairs
reconcile, and retained records are hash-identical. All17 focused controls
pass atc0f8:4 equivalent814/0,12 incorrect813/1,1 incorrect807/7.
Their95 identities/1615 hashes/54 unchanged proof hashes in two pairs reconcile
against live8a92; retained control/source records are hash-identical.
Full58604fb preserves538 transcripts but stops at `wrong-subtable-link-width`:
genuine813/1 is an actual producer assertion failure, not the stale expected
postcondition diagnostic. Root-bits/prefix pilots also produce clean813/1
assertion failures at the same cutpoint; all three matchers now reflect those
actual diagnostics without relaxing guards or changing mutations.
All94 non-harness inputs still match8a92. The changed control harness is itself
the95th frozen input. Fresh unrestricted756d814/0 now checks95 inputs and
106 production/288 proof bindings; all28 focused link/repeat/active-key/frontier
controls pass at7ad9:6 equivalent814/0,19 incorrect813/1,2 incorrect807/7,
1 incorrect806/8. All95 identities/2660 case hashes/108 unchanged proof hashes
in four pairs reconcile against live756d, and three genuine records are retained
hash-identically. All94 non-harness inputs match native-checked8a92.
Full586 has restarted ate13c.
No new whole-inventory qualification is claimed.
Whole-inventory qualification remains637/434; State/reader joins remain open.

The preceding active-key candidate passes fresh unrestricted814/0 at
`acceptance-216b7ff2142f481d99e29d0facd25214`:95 inputs,106 production/
288 proof bindings. Full585 at6ad0 stopped on a resource-contaminated active-key
rejection. A checked ghost equality after the actual assignment isolates that
producer obligation; the original bad mutation now gives clean813/1 at the
equality. Only its diagnostic matcher changes from invariant to assertion
failure, based on the genuine41dd log; all rejection guards are unchanged.
Preflight is586 controls/655 anchors/45 pairs/95 inputs after adding an equivalent
active-key control. All17 focused controls pass at7795:6 equivalent814/0,
7 incorrect813/1,1 incorrect812/2,1 incorrect811/3 and2 incorrect809/5.
Their95 identities/1615 final hashes/54 unchanged proof hashes in two pairs
reconcile; retained records are hash-identical. All34 production inputs match
the native-checked source. Native146, qualified Clippy and both
formatting roots pass. Runtime, models, domains and budgets are unchanged.
Full586 at `controls-2ebd67d84245411ba688ba93ad64a32e` stopped on
`equivalent-paired-repeat-extra-width`: genuine813/1 is resource-only in
`read_repeat_extra`; no qualified aggregate or45-pair audit exists.
Function-local prover isolation is being qualified, without runtime, model,
domain, mutation or budget changes.
Whole-inventory qualification remains637/434; actual State/reader joins remain open.

The preceding histogram-witness candidate passes fresh unrestricted814/0 at
`acceptance-44b5435572f84ff6a4fca55867d2ba3c`:95 inputs,106 production/
288 proof bindings. Full585 at8fbf stopped on a computed sharp-histogram
path simplifying to false plus the intended enumeration-frontier postcondition
failure, without an application summary or qualified aggregate. The exact
sharp witnesses now use explicit frontier certificates and ordinary checked
slot induction rather than computed path assertions. The path model, original
controls, storage expectations, runtime, domains and budgets are unchanged.
All seven unchanged focused controls pass atd451:2 equivalent814/0,
2 incorrect813/1,1 incorrect812/2 and2 incorrect809/5. Their95 identities/
665 hashes reconcile; retained records are hash-identical. All34 production
inputs match native146/quality-checked811/0. Inventory preflight remains
585 controls/654 anchors/45 pairs/95 inputs.
Full585 on the frozen814/0 source at
`controls-6ad0ee52fd504f7f89864cc707f416a7` stopped on an intended active-key
invariant failure plus loop resource exhaustion at813/1, without a qualified
aggregate or full audit. A local checked active-key cutpoint is being qualified.
Whole-inventory qualification remains637/434. Actual State/reader joins remain open.

The preceding closing-arithmetic candidate passes fresh unrestricted812/0 at
`acceptance-81fc99cf8e0242e2bec2f4ca1300d39d`:95 inputs,106 production/
286 proof bindings. Full585 atc7c2 stopped on an equivalent rounding rewrite's
genuine809/2 independent-certificate/empty-forest failures; no aggregate exists.
A universal zero-frontier closing lemma explicitly joins the positive-divisor
quotient interval to those inductions. Both original rounding controls pass
their079d pilot: equivalent812/0 and incorrect809/3;95 identities/190 hashes
audited and retained records byte-identical.
All27 bound production inputs remain identical to tested811/0. Runtime,
contracts/domains/budgets are unchanged. Full585 stopped on that snapshot
at `controls-8fbff9f8460741fe8d8157c46a713a5f` as described above; no full
aggregate or45-pair audit was completed.

The preceding suspended-alphabet candidate passes fresh unrestricted811/0 at
`acceptance-ce1eac113eb541199b7a533447550134`:95 inputs,106 production/
285 proof bindings. Actual alphabet/dynamic producers also export the
NeedAlphabet wire prefix and untouched table/workspace. Predicate opacity,
a suspension-model cutpoint, explicit unfolding and derived19-cell loop
extents repair proof robustness without changing semantics, domains,
executable bodies or budgets. Native146 and quality gates pass.
All585 controls/654 anchors/45 pairs/95 inputs preflight. Four unchanged
wire-prefix controls pass atbb32:2 equivalent811/0,1 incorrect810/1 and
1 incorrect809/2;95 identities/380 final hashes audited, retained records
byte-identical. Its585-case whole-inventory replay at
`controls-c7c20c73a71a4fbc82e8a623a14147d7` stopped as described above.
Two preceding wire-prefix runs were resource-contaminated, not qualified
semantic rejections; unsupported hide probes were removed.

The preceding producer-contract candidate passes fresh unrestricted810/0 at
`acceptance-d6539db23ffd4196a05be5afb1280778`:95 inputs,106 production/
284 proof bindings. The actual alphabet/dynamic header producers now export
constructed root-table extent/cell-width bounds, decoded-prefix bounds and
exact Complete/MissingEob outcomes. Existing bodies, preconditions and budgets
are unchanged. Native146, qualified Clippy and both formatting roots pass.
All581 controls/650 anchors/45 pairs/95 inputs preflight; all14 focused export/
count/EOB/model controls pass at949a:5 equivalent/9 incorrect,95 identities/
1330 final hashes/54 unchanged proof hashes in2 pairs audited and retained
records byte-identical.

The preceding production fixed-array caller candidate passes fresh unrestricted
810/0 at `acceptance-b42a1ebddb5a4aa287ed1c95546917a2`:95 inputs,
106 production/284 proof bindings. The actual decoder calls checked
literal/distance adapters with1332/592 arrays,288-cell workspace and unchanged
10/9 roots. Their exact result/storage frames exclude capacity refusal and
establish accepted-input success. Conservative/root-only backing, generic
288/32 domains and incomplete one-bit outcomes remain available in the
underlying constructor.

All146 native tests,19 FFI tests (1 ignored), qualified Clippy and both
formatting roots pass. All577 controls/646 anchors/45 pairs/95 inputs
preflight. All29 caller/tight-buffer/critical-regression controls pass atab4a:
9 equivalent/20 intended rejections. Its95 identities/2755 case-input hashes/
81 unchanged proof hashes in3 pairs are audited and all retained records
are byte-identical. This qualifiesb42a, not later producer-contract edits.
The preceding807/0 analytic eighteen are qualified at4d2d:4 equivalent/
14 incorrect,94 identities/1692 final hashes/54 unchanged proof hashes in2
pairs audited. The802/0 group eighteen are independently qualified at1bdae.
The resource-contaminated ce1f ledger run was repaired through an equality
cutpoint, preserving its mutation, contracts and solver budgets. Fresh808/0
and its3202 three-control pilot pass, with94 identities/282 hashes/27 unchanged
proof hashes audited and all retained records byte-identical.
The older full458 run stopped on an inspected wrong-link assertion matcher;
no stopped aggregate is qualified. Latest whole-inventory qualification
remains637/434, not the current577-case inventory.

Next complete the current-source whole-inventory replay while keeping its
inputs frozen, then establish
the actual decoder-state producer invariant: successful count parsing gives
257..286 literals and1..30 distances; count fields and decoded-prefix bounds
must survive Table/LenLens/CodeLens suspension/resumption; completed decoding
must provide the two in-bounds slices with all lengths<=15. Use those facts
to discharge the real adapters' remaining premises, not merely assume them
in another wrapper. Then continue literal/match/history and exact partial/
error-state induction. Fixed-array dimension/root joins are now production
proofs; the complete state-machine/decoder/public theorem is still open.

The first missing exported producer facts are now checked on actual source:
`read_alphabet_header` exposes its internal `constructed_root_bounds` facts,
and `read_dynamic_header` propagates those and the decoded-prefix bound for
`Lengths` outcomes. The three-bit alphabet prefix for NeedAlphabet is also
exported on current811/0. Next connect all facts through actual state transitions
and complete the current-source whole control replay.
The raw-pointer BitReader wrappers remain an explicit unproved boundary;
do not infer State or wrapper correctness from these kernel contracts.

The preceding analytic-capacity candidate passes fresh unrestricted802/0 at
`acceptance-d016b0a45ef54811a417f705b129fec1`:94 inputs,104 production/
279 proof bindings. A universal rounding-slack tail certificate replaces the
proposed large finite tables. Minimum short-prefix populations3/6 and even
forest costs give child bounds308/80 for complete286/30-leaf histograms.
Root capacities1024/512 yield1332/592. Independent complete paths attain both
forest bounds. Root clamping, root-only and incomplete one-bit cases join the
histogram bound to the actual typed-result model without a numerical-budget
premise. A pre-allocation ownership lemma bounds the candidate extent without
assuming it fits. The generic288/32 domain is unchanged.

All556 controls/625 anchors/45 pairs/94 inputs preflight; both formatting roots
pass. Eighteen group controls replay on this exact source. Analytic run3a8d
stopped at the wrong-slack mutation's genuine797/5 `requires not satisfied`
diagnostic, rather than its expected postcondition matcher. Inspecting that
transcript justifies a matcher-only correction after the source freeze ends.
The later fourteen-case run c1c6 stopped on a second inspected matcher:
omitted terminal coverage rejects800/2 at assertions. A session-only probe
collects the twelve remaining diagnostics without qualifying mismatches or
producing a successful control aggregate. Correct both matchers after the
concurrent source audit, run fresh acceptance and replay all eighteen.
Earlier group runs c8c6/00416 have no aggregate: the former needed an inspected
postcondition matcher; the latter exposed an equivalent, not incorrect, order
rewrite because selected first groups already exclude duplicate keys. Preserve
both histories, reclassify that case and exercise a bad closed upper endpoint.

Next finish focused qualification, then apply the pre-allocation bound in the
actual loop, retaining the existing conservative backing alternative and small
root-only domains. Discharge real286/30 cardinalities, requested10/9 roots,
workspace and1332/592 supplied slices. The native contract still requires the
larger linked-tree buffer: numerical bounds and a typed-result exclusion do not
by themselves prove tight-buffer access safety or the complete decoder.
Separate805/0 actual-source development already establishes the conservative-
or-tight root, finite-offset and candidate-storage helper obligations.
They are not canonical or installed in the native loop yet.

The preceding closing-cost candidate passes fresh unrestricted744/0 at
`acceptance-e34ce8de2d6341d38cb82ec7c5d376f9`:90 inputs,104 production/
245 proof bindings. Closing charges count canonical root boundaries crossed at
each depth. First long groups start on root boundaries, and a same-root leaf
attains each chosen width. The sparse Bellman forest-bound framework, a
nonvacuous tiny certificate and exact308/80 witness costs are now canonical.
All520 controls/584 anchors/41 pairs/90 inputs preflight; both formatting roots
pass. All15 closing/Bellman controls pass atcafa:6 equivalent744/0,
2 incorrect743/1,5 incorrect742/2 and2 incorrect741/3. All90 own identities,
1350 final hashes and50 unchanged proof hashes in2 pairs reconcile; retained
genuine records are byte-identical.
An earlier equivalent-weight witness failure stoppedf7f8 and pilots6b1a/5aab.
Quotient-interval derivation repairs the same witness contracts and unchanged
mutation: the744/0 equivalent pilotaf7a passes with90 own identities/90 hashes
audited and genuine records byte-identical. No stopped aggregate is claimed.
Separate773/0 development now proves the first-source prefix sum is bounded by
forest cost through injective per-depth root-key counting, plus a two-page
cost4 witness. It also joins a supplied certificate budget to the actual typed
no-capacity-error result for complete trees; the large certificate remains a
premise. These joins are now integrated into the newer canonical773/0 candidate;
their focused qualification is running.
Next qualify them, check the large finite certificates, and connect
the actual tight-buffer callers. Numerical1332/592 sufficiency is not established.

The preceding histogram-cost candidate passes fresh unrestricted713/0 at
`acceptance-aef19eb498444085bfd73ddd6885c316`:88 inputs,104 production/
230 proof bindings. The histogram-only sum joins selected source lengths,
normalized root keys, first groups and charges to the canonical source-prefix
sum. Adjacent detection and independent stopping-width existence are proved.
Complete-tree frontier/path coverage, the actual alphabet leaf budget and the
minimum-depth bound establish finite search premises and non-raising root clamp.
Root-only child cost is zero. Independent fixtures reject wrong leaf totals.
All505 controls/567 anchors/39 pairs/88 inputs preflight; both formatting roots
pass. All21 histogram controls pass at
`controls-5e033820738d417693d3a4b16da5f70c`:8 equivalent713/0,
4 incorrect712/1,7 incorrect711/2 and2 incorrect710/3.
All88 own identities,1848 final hashes and48 unchanged independent proof hashes
in2 pairs reconcile; genuine records are retained byte-identically.
The full505-control replay remains open. The first run exposed a misclassified
chained-bound rewrite: its genuine707/2 rejection is retained as a separate
shifted-start negative control, while the equivalent rewrite preserves the lower
bound explicitly. The second stopped run's missing-first-group mutation rejects
707/2 at assertions; its exact matcher changed after inspected transcripts and
fresh acceptance. Neither stopped run has an aggregate.
The709/0 run at5ea0 then stopped because the wrong frontier caused a preprocessing
`compute` failure without an application summary. Do not count it as a semantic
rejection. The713/0 source integrates inverse path soundness/capacity and derives
the unchanged fixture contract through SMT instead. Explicit scalar slot joins
repair the first unfolding attempt. The unchanged weak-terminal pilot rejects
711/2 at4afa with88 identities/88 final hashes audited.
The actual typed-result no-refusal theorem is conditional on the histogram cost
fitting the alphabet policy. The numerical1332/592 bound is still a premise, not
proved; finite maximum-cost certificates and tight-buffer caller joins remain next.

Inverse path soundness and the remaining-leaf capacity bound are now canonical.
The earlier separate719/0 development proved that a sparse Bellman certificate bounds
closed-layer forest cost over every covered path, plus a two-leaf positive
certificate and rejection of an omitted reachable child. The large certificate
and first-source/closing-cost equality remain open. The framework is now integrated
into the newer744/0 candidate, alongside root-boundary and width-attainment joins.
Exact closed-layer costs308/80 are proved for the two maximizing histograms,
without claiming a universal bound.
The session-only finite-DP probe visits149156
states for286/root10 and1680 states for30/root9, reproducing child maxima308/80.
Actual native construction of its maximizing histograms uses1332/592 cells.
This computation is not formal maximum-bound evidence.
Next join first-source charges to depth-closure charges. For depth `d > root`,
available prefix slots `a`, leaf count `c` and `q = 2^(d-root)`, the proposed
closing charge is `q * (ceil(a/q) - ceil((a-c)/q))`; shallower depths cost zero.
The finite transition is `(d,a,n) -> (d+1,2*(a-c),n-c)`, guarded by the proved
leaf-frontier and capacity constraints. A checked Bellman/finite certificate
must establish the maximum over every covered path, not trust the probe's output
or only its two maximizing witnesses. Preserve the generic288-symbol constructor
domain separately from the actual286/30 caller budgets.

The preceding cost candidate passes fresh unrestricted686/0 at
`acceptance-8f65eb48fa334b0f83ef57d7760b340f`:86 inputs,104 production/
206 proof bindings. Nine new proof bindings establish a cost-only certificate,
strict fresh-candidate frontier, monotone canonical source-prefix cost, page
removal/skipping induction, physical-cell reindexing and the actual typed-refusal
bridge including the rejected candidate. The independent two-page witness checks
child cost4 and attempted extents6/8. All484 controls/544 anchors/37 pairs/86 inputs
preflight and both formatting roots pass. All12 focused controls pass at
`controls-2db593957e2147aba8aea018024431a6`:5 equivalent686/0,3 incorrect685/1,
2 incorrect684/2,1 incorrect683/3 and1 incorrect681/5. Its audit reconciles86 own
identities,1032 final hashes and46 unchanged proof hashes in two pairs.
The first run stopped on an exact
diagnostic mismatch: the weak-frontier case rejects683/3 at assertions, not a
postcondition, without resource/compiler errors. Only its matcher changed after
inspection, followed by fresh acceptance; no stopped aggregate was fabricated.
Numerical1332/592 and tight-buffer caller joins remain open.

The separate actual-source prototype progressed through698/0,704/0,706/0 and709/0,
then was integrated into the current canonical candidate above. The686/0 controls
do not qualify these later inputs.

The preceding actual constructor candidate passed fresh unrestricted676/0 at
`acceptance-5e4784bd037248f998cc892b565ed05e`,84 inputs/104 production/
197 proof bindings. The real loop composes canonical cursor/count/source,
paired pages/openings, processed table progress, actual emit/advance/allocate,
termination and independent all-word linked semantics. Empty/invalid and
accepted incomplete paths remain. Typed later capacity refusal retains the
last successful ledger and committed state, identifying the uninstalled
candidate. Original root-only/small-buffer and legacy contracts are preserved.

The new first-opening predicate says that an opening is the first long source
in the sorted workspace with that canonical wire-root key. The real allocation
branch derives it from processed-source assignment and the fresh empty slot:
any earlier source with that key would already need an assigned page.
A separate first-opening ledger is retained across emissions, source advances
and allocation, alongside the existing population/epoch ownership certificate.
Refusal exports firstness for both the committed ledger and rejected candidate.
An independent two-page witness accepts the true openings and rejects opening
the first page one source late, even though its wire-root key is unchanged.

Six new normalization proofs establish unique remaining populations, stopping
widths, first-source positions and complete first-source window certificates.
A valid retained window equals the independently derived population and width
at its original histogram/source position. Existence and uniqueness justify
the mathematical width choice only under the source-valid window premises.
The shared scalar canonical-prefix join now stabilizes both fixtures.
All19 focused normalization/firstness/refusal controls pass against5e47 at
`controls-4bbb6592f83b4bfd977494060162a12b`:8 equivalent676/0,6 incorrect675/1,
4 incorrect674/2 and1 incorrect673/3. The audit reconciles84 own identities,
1596 final hashes and44 unchanged proof hashes in two pairs; genuine records
are retained byte-identically. That snapshot's inventory was472 controls/
530 anchors/35 pairs/84 inputs. Both formatting roots pass and runtime bodies
are unchanged from existing native144/FFI/qualified-Clippy gates.
The first attempt stopped on the equivalent width-plus-zero choice rewrite.
A named candidate predicate and explicit existence/selection joins repair that
same equivalent case676/0 without domain/budget changes. Both wrong variants
reject675/1 at the explicit assertion; matchers were refreshed after transcript
inspection and fresh acceptance rerun. Stopped attempts have no fabricated aggregate.

All13 focused controls pass against precedinga0ab670/0: eight new firstness/ledger controls
and five result/refusal controls, including two paired production/model cases.
The first attempt stopped on a bad-ledger mutation's additional loop solver
exhaustion. Explicit ledger identity/firstness cutpoints repair the unchanged
case:669/1,84 own identities/84 final hashes audited, without changing budgets
or domains. Refreshed13 replay: `controls-a744e7dedf764939b32a927869e4c2fb`:
5 equivalent670/0,4 incorrect669/1 and4x668/2. All84 own identities,
1092 final hashes and44 unchanged proof hashes in two pairs reconcile;
genuine records are retained byte-identically.
That snapshot's inventory was466 controls/524 anchors/35 pairs/84 inputs.
Those controls do not qualify the later normalization source.

The preceding664/0 snapshotfc55 passed all five refusal controls at
`controls-2fe681e37e824b4593364ede7bfbb1aa`:2 equivalent,2 incorrect663/1 and
1 incorrect662/2, with84 own identities,420 final hashes and44 unchanged proof
hashes in two pairs audited. Its full458 replay/audit runs at
`controls-b42fea3c8db54b03b0a2cf8e6bbd6713`; all84 baseline identities match
fc55. It cannot qualify subsequent firstness edits. The superseded7244
full446 replay was stopped; its partial transcripts remain at
`controls-a5d8025e03fc402fae1e9d2d11faa6f4`, without a completed aggregate.

The larger linked backing premise is still `2^root+2^max`. Next prove a tight
aggregate chosen-width cost for these first-source canonical groups, including
the rejected adjacent candidate; then establish production1332/592 storage
sufficiency and actual caller premises. Firstness is a prerequisite, not that
aggregate bound. The physical ledger's uniform `max-root` bound is insufficient.
Individual group-width normalization and physical-to-canonical prefix-cost
reindexing (including the current rejected group) are proved in the latest
unrestricted candidate. Next bound that independent sum under the actual
caller alphabet-size/root/depth limits. Do not assume the generic288-symbol
constructor and actual dynamic literal caller have identical size premises.
The reindexing induction uses a cost-only page/opening certificate rather
than assuming removal of an arbitrary page preserves physical `pages::valid`
at a smaller `used`: other page bases need not move. Assigned processed sources,
unique first openings and openings strictly before the processed bound identify
the same groups on both sides of the sum. At refusal, derive that strict bound
from the candidate's fresh empty key: an installed opening at the candidate's
position would have the same source/key and contradict freshness. The active
successful page can instead open at the current, not-yet-emitted position;
do not silently apply the strict-prefix lemma at that different program point.
Whole-decoder, wrapper, encoder and public-boundary obligations remain open.

Earlier chain: source coverage612/417 -> frozen opening certificates617/426 ->
ownership637/434 -> table progress/completion659/0 -> actual general
constructor/result664/0 -> retained first-source provenance670/0 ->
canonical opening normalization676/0 -> physical/canonical cost reindexing686/0 ->
histogram-only cost/frontier coverage709/0 -> inverse path soundness/capacity713/0.
The latest fully qualified source is stillc4be637/434:
79 equivalent/355 incorrect,82 own identities/35588 final hashes/693 unchanged
proof hashes in33 pairs audited. Later sources differ and need separate
qualification. Preceding success-onlyc8c6 passed660/0 and all28 focused controls:
9 equivalent/19 incorrect,84 own identities/2352 final hashes/22 unchanged
proof hashes in one pair audited. Earlier7a0b passed21 focused controls:
7 equivalent/14 incorrect,84 own identities/1764 final hashes/22 unchanged proof
hashes in one pair audited. Neither qualifies subsequent source changes.

## Frozen references and decomposition

Reference editions are the May 1996 publications: RFC 1950 version 3.3,
RFC 1951 version 1.3, and RFC 1952 version 4.3. All mathematical byte lengths
are counts of eight-bit octets; wire endianness is stated separately from host
integer representation. Errata/legacy differences require explicit adjudication;
these models do not silently incorporate later errata.

Normative sources: <https://www.rfc-editor.org/rfc/rfc1950>,
<https://www.rfc-editor.org/rfc/rfc1951>, and
<https://www.rfc-editor.org/rfc/rfc1952>.

Several reference/compatibility decisions remain open. RFC 1951 3.2.7
states 1..32 distance-code lengths, but the inherited parser rejects counts
above 30. In [madler/zlib#1068](https://github.com/madler/zlib/issues/1068),
the upstream maintainer calls the RFC range an inadvertent omission and
endorses zlib's narrower limit. Preserve the current runtime behavior during
kernel work, but do not silently narrow the frozen RFC model or claim
whole-parser conformance before this discrepancy is explicitly adjudicated.
Likewise, the code-284 table range 227..257 versus its five extra bits needs
explicit interpretation before an extra-bit parser theorem. The current
metadata proofs do not adjudicate the extra value 31; this is not a confirmed
fork defect or a reason to silently change runtime behavior.

The RFC Editor's [RFC 1951 errata register](https://www.rfc-editor.org/errata/rfc1951)
was checked on 2026-11-10. Technical erratum
[7764](https://errata.rfc-editor.org/eid7764/) proposes changing section
3.2.5's length/distance extra-bit wording from most-significant-first to
least-significant-first. It is **Reported**, not verified. Resolve this
against section 3.1.1 before proving actual extra-field decoding; do not
silently assume a wire-order exception or adopt the proposed correction as
approved RFC text. Technical erratum
[8429](https://errata.rfc-editor.org/eid8429/), also **Reported**, clarifies
that the no-distance case means a single distance code *length* of zero,
not a zero-bit Huffman code. Retain that interpretation question when
extending the distance-constructor exception. These are normative review
items, not newly confirmed runtime defects, and do not change the frozen
May 1996 authority or the current three-bit header proofs.

| ID | Reference chunk | Production boundary | Required induction/join |
|---|---|---|---|
| A1 | RFC 1950 2.2, 8.2, 9: Adler sums | `adler32\generic.rs`, short kernels, combine | Per-byte sums -> delayed reduction -> packing -> chunk composition -> real callers |
| B1 | RFC 1951 3.1, 3.1.1: bit/byte order | `inflate\bitreader.rs`, `deflate\pending.rs` | Available bits, offsets, refill/drop, unchanged tails; Huffman order differs from other fields |
| H1 | RFC 1951 3.2.1-3.2.2: canonical codes | `inflate\inftrees.rs`, `deflate\trees_tbl.rs` | Length counts -> code assignment -> prefix decoding; oversubscription/incompleteness and table capacity |
| D1 | RFC 1951 3.2.3-3.2.4: block framing/stored data | `inflate.rs`, `deflate\algorithm\stored.rs` | BFINAL/BTYPE -> alignment -> LEN/NLEN -> exact payload and next cursor |
| D2 | RFC 1951 3.2.5-3.2.7: fixed/dynamic blocks | `inflate.rs`, fixed tables, `inftrees.rs` | Tree production -> symbol decoding -> extra bits -> literal/match transitions |
| W1 | RFC 1951 3.2.3, 3.2.5: history | `inflate\window.rs`, `inflate\writer.rs` | Distance/history validity -> overlapping copies -> window wrap -> exact decoded prefix |
| E1 | RFC 1951 3.2-3.3: encoder conformance | `deflate.rs`, `deflate\algorithm`, `sym_buf.rs`, `longest_match.rs` | Match discovery -> token validity -> emitted codes -> RFC decode equals original input |
| Z1 | RFC 1950 2.1-2.3: zlib wrapper | header/trailer branches in `inflate.rs`, `deflate.rs` | CM/CINFO/FCHECK/FDICT -> dictionary identity -> DEFLATE -> big-endian Adler trailer |
| G1 | RFC 1952 2.2-2.3.1.2: gzip | `crc32`, gzip branches | Polynomial CRC -> header flags/optional fields/FHCRC -> DEFLATE -> little-endian CRC and ISIZE; member boundary policy |
| S1 | zlib API authority, not an RFC | `stable.rs`, slice helpers, `libz-rs-sys` | Allocation/state initialization -> real parser/encoder -> complete Result/state/counters/frames -> FFI |
| V1 | Backend equivalence, not an RFC | Adler SIMD, CRC braid/intrinsics, deflate optimized paths | Each actual implementation refines the same canonical model; dispatch establishes feature and alignment premises |

This is an initial source map, not a cfg-aware complete function inventory.
No percentage of the production crate is claimed.

## Execution order and acceptance

The qualified frozen-opening-certificate tranche has fresh617/0 at
`acceptance-6f707047e914485e84905b55b7a8a7ac`:80 inputs,104 production/
151 proof bindings. The opening records symbol/position/length and the
then-remaining population, normalized-cursor provenance and canonical wire
key. Its chosen width covers every same-wire-root source. Successful native
allocation conditionally supplies that certificate without changing any
precondition or executable body. A complete six-source fixture pins
root2/key1/width1 and excludes another root; a native accepted-constructor
fixture pins both pages, exact leaves/links and untouched storage. These
are kernel witnesses, not public-stream or general-loop proofs.
Native/extracted144 and established package gates pass. All17 focused controls
pass at `controls-971369b5ea204dbf9846c3a15cf48949`;80 identities,1360 final
hashes and80 unchanged proof hashes in four paired cases reconcile, with
genuine records retained. Full426 passes at
`controls-50a1e2d8596246e5b5087dd56b6b18ed`:76 equivalent and350 incorrect
cases, with80 identities,34080 final hashes and660 unchanged independent
proof hashes in33 paired cases audited. Genuine records are retained.
The opening-certificate snapshot is6f70617/426; the ownership continuation
above is qualified at c4be637/434. The later actual general-loop candidate
instantiates post-advance context and retains per-root snapshots while counts
mutate. Production-tight storage and caller joins remain open as described above.

Accepted source-coverage forwarding has fresh612/0 at
`acceptance-75ec6adbc2144eebbd7716c9d1756d4d`:78 inputs and104 production/
148 proof bindings. The actual allocation and allocation/link callers now
forward same-root original-source width coverage on both acceptance and
rejection, without changing their executable bodies or preconditions.
Native/extracted143 and established package gates pass. All12 focused controls
pass at `controls-17730853e7ce427995b5c42c680b5658`;78 identities,936 final
hashes and76 unchanged proof hashes in four paired cases reconcile, and
genuine records are retained. All417 full controls pass at
`controls-e99f214638e24c5d9a53039370664785`:73 equivalent and344 incorrect.
All78 identities,32526 final hashes and627 unchanged proof hashes in33
paired cases reconcile; genuine full records are retained byte-for-byte.
Latest qualified snapshot is own75ec612/417. Next instantiate this caller
contract at the post-advance opening position/length/population, freeze that
certificate per root, then retain it independently of later count mutations.
Bind the actual link-prefix argument to that source's canonical wire root.
Do not substitute the preceding emitted symbol's position for the opening
position. The complete constructor/source/storage/capacity joins remain open.

Accepted page ownership/native allocation has fresh612/0 at
`acceptance-47c14f9f3d9a457e8f9c4c85ec0021be`:78 inputs and104 production/
148 proof bindings. Its independent root-slot ledger proves Code-cell sums,
nonoverlapping adjacent allocation, root-only preservation and used<=49152
and `u16::MAX`. The real successful allocator conditionally preserves this
ledger when the old slot is empty. Private ghost fixtures are not accepted
constructor-source witnesses. Native/extracted143 and established package
gates pass. Focused16 passes at `controls-db28cb90b6a846c3973277ff04943a9d`;
the audit reconciles78 identities,1248 final hashes and76 unchanged proof
hashes in four paired cases. Genuine focused records are retained.
All413 full controls pass at `controls-93cd462c467642f78cd232b29a30fbfeb`:
71 equivalent and342 incorrect. All78 identities,32214 final hashes and
627 unchanged proof hashes in33 paired cases reconcile; genuine records
are retained byte-for-byte. That own47c1612/413 snapshot is superseded above.
Next join the ledger to original-source progress and actual emitted cells,
derive empty slots from wire-root no-revisit, and retain the opening
source/population certificate while later counts change. Bind active-page
metadata to layout, preserve root links/prior pages/untouched storage, and
derive offset margins. Establish table containment and exact partial-prefix
capacity rejection separately;49152 does not establish1332/592 sufficiency.
Keep the existing root-only/small-buffer and CodeLengths results intact.

Accepted canonical subtable-width coverage has fresh600/0 at
`acceptance-08d41e327d654c23abae3da6b2815f49`:76 inputs,104 production/
139 proof bindings. Actual `subtable_width` now conditionally covers every
original-source symbol in the current root, without changing its algorithm,
numeric contract, preconditions or termination. The remaining-population
lookahead boundary is connected to canonical intervals. Checked root-quotient
order and reversal show no old wire-root revisit after a root change.
Independent complete fixtures pin another-root exclusion and wire order0,2,1,3.
Native/extracted143 and established package gates pass.
All403 controls/459 anchors/33 paired cases preflight. Preceding a4e4
focused20 aborted on preprocessing of a false computed root-scale fixture;
no aggregate is accepted. Scalar-input-only computation preserves all model
expectations/domains/resources. Fresh08d4 remains600/0 and the exact challenge
rejects cleanly594/6;76 own identities/final hashes reconcile.
All20 repaired focused controls pass at
`controls-f08765da7563486d8e40add8cbb151c6`;76 own identities,1520 final
hashes and72 unchanged proof hashes in four paired cases reconcile.
Genuine records were audited/copied after recovering a formatting-only wrapper
error, without rerunning the completed proofs. All403 full controls pass at
`controls-23fec8d052634ab6983871473a0d5bfa`:68 equivalent and335 incorrect.
All76 own identities,30628 final hashes and594 unchanged proof hashes in33
paired cases reconcile; genuine full records are retained byte-for-byte.
That own08d4600/403 snapshot is superseded by page ownership above.
Actual constructor page/progress/error joins are open.

Accepted canonical child-emission bridge has fresh577/0 at
`acceptance-0d4700ebb093412ea5d21d66cb1b43b9`:74 inputs,104 production/
128 proof bindings. Prefix decomposition, full-cache projection and child
replica equivalence connect the actual emitter's unchanged write matrix to
the original source histogram/canonical prefix. Its conditional contract
supplies the matching leaf and exact nonmatching selected-cell frame.
Independent child contexts/effects pin both prefixes, wrong-root rejection
and high cached bits. Native/extracted143 and established package gates pass.
All390 controls/439 anchors/31 paired cases preflight. All16 focused controls
pass at `controls-e27d3bf3ec3248d184250af6f2755dbd`;74 own identities,
1184 final hashes and34 unchanged proof hashes in two paired cases reconcile.
Genuine acceptance/focused records are retained byte-for-byte.
All390 full controls pass at
`controls-c7379bff5f0f45bdafb6b7a1a8d999f7`:65 equivalent and325 incorrect.
All74 own identities,28860 final hashes and527 unchanged proof hashes in31
paired cases reconcile; genuine full records are retained byte-for-byte.
That child-emission snapshot was own0d47577/390; width coverage above
supersedes it. General page ownership, processed-prefix completion,
allocation/capacity outcomes and public premises remain open.

Accepted linked-table semantics/native-index join has fresh567/0 at
`acceptance-dab6561f4d204b4d87477b38a38dc177`:73 inputs,104 production/
121 proof bindings. The independent relation describes root/child containment,
unique canonical source-prefix leaves and cumulative consumed bits for every
raw `u64` cache. A checked corollary preserves the original direct-root
relation. Independent empty/extent/full two-level fixtures establish the new
relation's non-vacuity. The actual native index kernel supplies conditional
selected-cell meaning without changing its executable body or preconditions.
Native/extracted143 and established package gates pass. All380 controls/
429 anchors/31 paired cases preflight. All14 focused controls pass at
`controls-7cae3758ecbd4cce860272419571ed30`;73 own identities,1022 final
hashes and64 unchanged proof hashes in four paired cases reconcile.
Genuine acceptance/focused records are retained byte-for-byte.
All380 full controls pass at
`controls-97506f93257b4b27948b10bc6cb1455f`;73 own identities,27740 final
hashes and496 unchanged proof hashes in31 paired cases reconcile.
Genuine full records are retained byte-for-byte.
That linked-table snapshot was owndab6567/380; the child-emission continuation
above supersedes it.
General constructor progress/allocation/capacity and public state premises
remain open; model and conditional-consumer proofs do not close them.

Accepted actual fixed-literal source/getter join has fresh550/0 at
`acceptance-6aa5638f48bb466e944b1366aac65f3d`:71 inputs and104 production/
111 proof bindings. Independent nine-bit/source-range selection now agrees
with generic canonical prefixes and uniqueness. Exact metadata and eleven
finite fixtures pin literal/EOB/length/reserved meanings.
The original512 cells occur once in32 real const producers of16 cells; the
actual flattening loop verifies every copied cell and termination. Checked
exec `LENFIX` and the getter connect the native source, and both normal
literal selections use that getter. This modular const-time layout is
necessary to qualify bad-cell counterexamples without increasing verifier
or compiler resources. Native/extracted143 and established package gates
pass on the preceding executable source; native143 and format/diff checks
pass again for this ghost-only refinement. All370 controls/419 anchors/31
paired cases preflight. On preceding70ac all18 focused controls pass at
`controls-b9957992a6754df0b487db911511d5b1`;71 own identities,
1278 final hashes and30 unchanged proof hashes in two paired cases reconcile.
Its full370 replay at `controls-23e2e0a52a204f69a83a25f652e961c3` aborted on
a resource-contaminated wrong-first-width rejection in block448. Current6aa5
checks sixteen independent cells per actual producer before sequence
extensionality, preserving every obligation and original budget.
The exact failed width challenge now rejects cleanly514/36.
All29 expanded focused controls pass at
`controls-e0a7cefaa3444ba0941078f89f5fd10f`;71 own identities,2059 final
hashes and30 unchanged proof hashes in two paired cases reconcile.
Current and preceding primary records are retained separately, byte-for-byte.
All370 full controls pass at
`controls-78acc1bb9a06437f96465e4265536c8c`;71 own identities,26270 final
hashes and465 unchanged proof hashes in31 paired cases reconcile.
Genuine full result/source records are retained byte-for-byte.
That continuation's qualified snapshot is own6aa5550/370, superseded above.

The general-constructor join uses the accepted linked-table relation:
canonical root prefixes select either a direct leaf or a contained child
region, whose leaf consumes its own bits plus the root width. Preserve the
existing root-only/CodeLengths theorem as a checked corollary rather than
weakening its root-equals-maximum predicate. The real loop must maintain
processed-prefix semantics, disjoint allocation/link frames and exact
capacity-rejection partial frames; the present root-only invariant makes
allocation unreachable. Fixed-limit sufficiency and public supplied-slice
premises remain separate open obligations.
The intended induction records ghost page descriptors only when the real
allocation/link succeeds: distinct root prefixes own adjacent child regions,
while the active region may still contain unwritten cells. Processed source
prefixes determine leaf writes; link slots and those writes determine the
exact storage frame. Capacity rejection must retain the processed-prefix
state and witness the refused allocation, not allow an arbitrary failure.
Preserve the inherited small root-only buffers; sufficient-storage premises
for newly admitted linked cases must not narrow that existing domain.
None of these constructor progress/budget obligations is discharged by the
accepted lookup relation.
Before lifting the emitter step through that loop, connect the actual
lookahead's chosen width to all remaining canonical symbols in the same root
prefix. Remaining-histogram counts and the normalized canonical cursor must
show that no later same-root symbol exceeds the allocated child width, and
that moving to a different root cannot revisit a completed region.
The coverage/no-revisit lemmas and actual width contract are implemented in
the accepted continuation above; their general-constructor induction and page-ownership
join remain open. A local numeric width bound alone does not establish them.
Accepted incomplete trees have maximum width1,
so preserve their existing direct-root path rather than inventing child holes.

The next constructor obligations below are planned, not established:

- Use this implementation's actual dynamic caller profile, not classic zlib
  defaults: `inflate.rs:1686-1705` requests literal root10 and distance root9.
  The backing arrays at `inflate.rs:451-453` have1332 and592 cells respectively
  (`table_constants.rs:5-7`). Proving these fixed limits sufficient for valid
  source trees remains separate from proving correct capacity rejection.
- A successful page descriptor must retain its root key, adjacent physical
  extent, opening source position/length and opening remaining-population
  certificate. The active width is chosen at allocation, not recomputed from
  the later changing histogram. Lift same-root width coverage from that
  opening certificate; use canonical-order/wire-key no-revisit to preserve
  earlier pages, without assuming wire keys increase numerically.
- Derive storage and `u16` offset bounds from distinct root ownership and
  native width bounds. For linked cases, at most `2^root` pages of size at most
  `2^(max-root)` give a candidate total bound `2^root + 2^max <= 49152`.
  This cardinality/extent argument still needs proof. Keep the direct-root
  storage domain unchanged; do not impose that larger bound on old small
  buffers. For uncapped Codes allocations, sufficient storage needs its own
  explicit input-domain argument.
- Reuse the preparation contract's exact empty/invalid/root-refusal frames;
  not every early `Finished` outcome leaves the table unchanged. In the loop,
  a failed `advance_and_link` advances local layout but preserves the current
  table. Its returned error must retain all already-emitted source prefixes
  and sorted workspace, identify the refused adjacent region and exact
  alphabet policy, and must not claim rollback to the original table.
  Do not append a successful-page descriptor for that rejected region.

Accepted actual fixed-distance source/getter join has fresh504/0 at
`acceptance-a313194cbb334921b94e940781358a96`:71 inputs and70 production/
107 proof bindings. The original32 literal cells are produced by a checked
native const function, retained in exec `DISTFIX`, and returned by a checked
getter used by both normal distance selections. The checked field constructor,
independent reversal/prefix/table bridge and five independent cells supply
the source-to-semantics path. No assumption or proof-only executable substitute
is used. Native/extracted143 and all established package gates pass.
All352 controls/393 anchors/29 paired cases preflight. Corrected focused14
passes, with71 own identities/994 final hashes/30 unchanged proof hashes
in two paired cases audited. Full352 passes at
`controls-98a52c1b12c54b62941781310ccec176`, with24992 final own-source hashes
and435 unchanged proof hashes in29 paired cases audited. That continuation's
fully qualified source is owna313504/352; the literal continuation above
supersedes it. Next join actual public literal/distance production and the
general subtable loop. Neither native fixed-table comparison replaces these
source proofs.

The literal source join reverses the nine low root bits to a canonical
MSB-first integer `r`. Independent source ranges select symbol
`256 + r/4` for `r < 96`, `r/2 - 48` for `96 <= r < 384`,
`r/2 + 88` for `384 <= r < 400`, and `r - 256` thereafter.
The respective leaf widths are7/8/8/9. Establish those source assignments
against the generic canonical-prefix model and existing checked uniqueness,
not against the executing builder. Pin native EOB opcode96 and reserved
opcode64 separately from broader generic operation classification.
Then prove every original literal cell through the actual const producer/
getter, retaining the original512 data entries and twofold/fourfold root
replication. This design is now implemented and fully qualified in the bridge
above. Continue actual dynamic subtable
construction/containment and literal-distance caller semantics; fixed-table
validity alone does not establish available input, exact code/extra-bit
consumption, EOB state transitions or match/history safety.

The accepted fixed-tree foundation has fresh492/0 at
`acceptance-669fe641ed974aa7a59aad53207eb38f`: independent RFC source ranges,
prefix-population counts, canonical code formulas, finite boundary fixtures
and complete accepted distributions. All11 focused controls pass with70 own
identities and770 final hashes audited. Full338 passes at
`controls-8ac4257c192d42a49eae47d5810cac97`;23660 final own-source hashes
and405 unchanged proof hashes in27 paired cases reconcile. Latest fully
qualified source is own669f at492/338.
The foundation alone adds no executing code and does not connect the actual
fixed constants/getters. The later distance candidate is described above.

The accepted native root-lookup join has fresh481/0 at
`acceptance-c3dd6353c65e43c7a574081267650d8e`: root1..15, arbitrary raw cached
bits, exact selected cell and conditional all-alphabet canonical meaning.
The Codes wrapper and normal literal/distance state-machine root probes use
the same inlined kernel; the latter's table/state/bounds premises and complete
decoder proof are not discharged. Native/package gates and focused19 pass,
with1292 final own-source hashes and28 unchanged proof hashes in two paired
cases audited. Full327 qualification passes at
`controls-23a02659af5f4721b992d3f4d244a795`;22236 final own-source hashes
and378 unchanged proof hashes in27 paired cases reconcile. Latest fully
qualified lookup source is preceding c3dd at481/327. No availability or byte-identical
speculative-completion claim is made. Accepted shapes and semantic invalid
classification must be included explicitly in any future stability theorem.

Accepted all-alphabet root-only continuation has fresh478/0 acceptance at
`acceptance-ee258ca466014caaa47ac668539e8894`, native/extracted143 and the
established package gates. Focused16, seven inherited loop controls and
full322 pass with own-source audits; the full audit reconciles21896 final
hashes and378 unchanged proof hashes in27 paired cases.
Own ee25 at478/322 is the preceding qualified snapshot. `specs\root_table.rs` expresses
canonical symbol/leaf selection, with no executable replay. The actual loop
now maintains processed-prefix semantic progress, completes full trees or
the accepted one-bit incomplete hole, and recovers the original exact
CodeLengths theorem as a corollary. The requested root must be at least the
maximum supplied length; actual table/workspace containment is an explicit
premise. Complete subtable construction, fixed-capacity sufficiency, static
fixed-table joins and public literal/distance parser/decoder joins remain
separate next dependencies. No executing algorithm change is made.

1. Establish ordinary Cargo behavior and a pinned isolated Verus package.
   Keep the runtime dependency graph and declared MSRV unchanged.
2. A1: prove actual short checksum kernels and combine arithmetic; prove
   requirement-facing byte-step, initialization and concatenation properties.
   Use independently fixed outputs, including overflow/reduction frontiers.
3. Join the full delayed/unrolled scalar implementation to A1, including
   NMAX overflow bounds and empty/noncanonical seed behavior. Then discharge
   every real scalar/SIMD caller's kernel preconditions; leaves do not prove
   those callers.
4. B1 and H1 precede D1/D2; W1 precedes the complete D2 decoder theorem.
   Use one state refinement invariant, not a bank of assumed parsed results.
5. Connect D1/D2/W1 to Z1; independently establish G1's CRC and gzip framing.
   Model truncation, invalid syntax, trailer mismatch, dictionary and output
   exhaustion distinctly. Preserve first-error and partial-write behavior.
6. E1 proves accepted token production, then serialization and input roundtrip;
   exact compression bit patterns are not required by the RFC.
7. S1 composes real public entry points with allocation and all state
   transitions. V1 and target-specific lifetime/unsafe obligations close
   dispatch/FFI gaps rather than hiding them behind trusted stubs.
8. Each accepted stage requires a fresh unrestricted `--no-cheating` run,
   per-function source bindings, explicit lifetime mode, native regression
   tests, and controlled intended-failure mutations. Retain the exact source,
   tool and output identities. Do not equate vstd counts with project coverage.
   The header-order requirement is also pinned literally, separately from
   the modeled permutation/inverse. Paired controls change both production
   and model while keeping that RFC obligation fixed; equivalent paired
   edits must still verify. Preserve every final mutated-file hash and reject
   compiler, unsupported-operation or resource failures as inconclusive.

## Independent assurance and exclusions

The initial implementation completed A1's entire scalar caller, not only its
leaves: all scalar producer/kernel joins, delayed arithmetic bounds and
concatenation are checked. Public dispatch and SIMD joins remain open.
All B1/H1/D1/D2/W1/E1/Z1/G1/S1/V1 whole-component obligations remain open.
The next dependency-ready work is B1, H1, CRC's scalar semantics, and Adler
dispatch/backend correspondence; none may be inferred from A1's result.

The CRC continuation targets RFC 1952's complemented bit/byte recurrence for
all `u32` seeds and byte slices, then the actual byte/word/braid producers.
The reflected polynomial-product contract is total over all two `u32`
operands, including zero; the public combine-operator function must establish
this contract without assuming that callers used a particular constructor.
Generated table entries must be proved equal to repeated polynomial shifts
before using them as an oracle for a byte-loop proof. Generator/exponentiation
and braid/dispatch joins remain distinct from that arithmetic leaf.

The current CRC tranche verifies the total multiplication/public-op join,
the generic table builder, and the actual static-table/getter/byte-consumer
chain. The initially open const-initializer join is now closed: placing
`cfg_eval` before the const-function annotations expands nested cfg attributes
before Verus erases the const-evaluated body. No table oracle is assumed.
See the acceptance records and confirmed zero-operator hang in
`verification-results.md`.

The next CRC generator theorem must return
`shift_bits(ONE, 8 * length)` for every `u64` length, not just values
constructed by a test. Keep that linear-exponent recurrence independent of
the production binary loop and its cached powers. The induction path is:

1. Establish shift composition, product linearity in the second operand, and
   the reduction identity `product(POLYNOMIAL, value) == shift_bits(value, 32)`.
   A checked finite-basis proof can lift the reduction identity to every
   `u32`; do not assume polynomial irreducibility or a multiplication law.
2. Derive multiplication by `shift_bits(ONE, exponent)` as an exact shift of
   any operand. Check the actual 32-entry `X2N_TABLE` against squared
   monomials, including its wrap from the last entry back to the first.
   Prove the period for power indices rather than treating the cache as an
   oracle or defining the canonical result by that same cache.
3. Join actual `x2nmodp` using residual-exponent conservation and decreasing
   remaining length. Its incrementing `u32` power index needs an explicit
   entry bound and a proved at-most-64-iteration budget. Current direct
   callers use initial indices three (`crc32_combine_gen`) or six (the ARM
   and LoongArch interleaved backends); those caller premises must be
   discharged, not generalized to arbitrary overflowing private indices.
4. Join actual `crc32_combine_gen` and `crc32_combine`, then prove raw-update
   concatenation and affine seed/XOR transport. This connects the generated
   operator to independently specified checksum concatenation: the first
   block may start from any raw seed, while the second block's independently
   computed checksum starts from zero. Include empty operands and a second
   byte length representable by `u64`; do not assume arbitrary independently
   seeded second checksums satisfy the same combine formula. ISA/backend/
   dispatch proofs remain separate even after a correct shared generator.

This is a source-grounded pending induction plan, not an established theorem.
The algebraic prerequisites now pass focused verification: shift composition,
right-linearity/shift transport, reflected identity, commutativity, universal
monomial transport and polynomial reduction (CRC proof module61/0; explicit
CRC production/proof scope71/0). The proof uses finite coefficient decomposition
instead of assuming ring laws or irreducibility. All ten focused controls pass,
with independent function-only0/1 rejections for paired OR-for-XOR corruption
and a missing high-count shift. Fresh ed6a/b6b6 qualifies992/0 with150
production bindings and all ten selected controls: three equivalents and seven
intended semantic rejections. All157 source identities/1570 case hashes/90
unchanged independent proof hashes across two pairs reconcile; three genuine
records are retained. The25 added checks are algebraic proof obligations,
not new production functions. No full855-control or full177-test native replay.
The algebraic tranche alone does not establish the actual cache, its wrap/period
or the binary generator/caller joins; the target stays the independent linear
shift recurrence.
The subsequent actual-cache/generator continuation now passes focused104/0:
all cached squares/wrap, the derived32-index period, a64-iteration/index budget,
the real all-`u64` generator and Rust combine kernel, and independent affine
checksum concatenation (arbitrary first seed, second seed zero). Fourteen
focused controls and independent cache/concatenation-seed rejections pass.
Fresh4110/e0d5 qualifies1025/0 with153 production bindings and fourteen selected
controls:3 equivalent1025/0,8 rejections1024/1, wrong second-seed1023/2,
high-shift1022/3 and paired OR-for-XOR1016/9. All158 identities/2212 case hashes/
92 unchanged independent proof hashes across two pairs reconcile;3 genuine
records are retained. The actual generator covers every `u64` length, with
private index overflow excluded by the checked64-iteration entry bound.
No full866-control or full177-test native replay. C-ABI conversion and optimized
CRC backend/dispatch joins remain separate.
The relevant direct callers are `crc32\combine.rs`, `crc32\acle.rs` and
`crc32\loongarch.rs`; the actual cached powers live in `combine.rs`.

The next scalar word boundary is the actual generated word table and its
byte-contribution reduction. The native word loop now calls a shared indexed
reducer with the exact result `raw_update(0, bytes)`; its weighted-prefix
invariant is derived from the existing byte recurrence and shift algebra.
The actual static initializer discharges the table premise. Canonical CRC
focus108/0, nineteen native CRC tests and qualified lint/formats pass.
Fresh4f52/c71d qualifies1029/0 with154 bindings and all nine controls:
2 equivalent1029/0,6 incorrect1028/1 and paired high-byte OR1025/4.
All162 identities/1458 hashes/94 unchanged proof hashes across two pairs
reconcile;3 genuine records are retained. The independent weighted-prefix
function rejects the paired high-byte corruption0/1. This does not discharge the
outer word-state fold, byte-order/alignment conversion or braid accumulation.
The pinned target's four/eight-byte width is checked by native const assertion;
other targets and performance remain separate qualification obligations.
Seed transport is now joined to the actual pre-reduction word/CRC/lane XOR,
without replacing the native wide operation by per-byte seed processing.
Six lemmas establish arbitrary-length seed injection and the little-endian
representation bridge. Focus126/0, native20 CRC tests and qualified lint pass.
Fresh72c4/0817 qualifies1047/0 with155 bindings and nine controls:
2 equivalent1047/0,5 incorrect1046/1, fourth-byte1045/2, paired low-byte1043/4.
All164 identities/1476 hashes/96 unchanged proof hashes across two pairs
reconcile;3 genuine records are retained. The independent word-byte theorem
rejects paired corruption3/1. No full884-control or full179-test native replay.
Actual byte conversion and complete single-word update now qualify4db8/e40e
at1053/0 with157 bindings. Canonical132/0, native20 CRC tests and qualified
lint/formats pass;7 controls pass1 equivalent1053/0,4 incorrect1052/1 and
2 paired1051/2. All166 identities/1162 hashes/147 unchanged proof hashes
across three pairs reconcile;3 genuine records are retained. Both paired
byte-order and upper-word truncation corruptions pass producer-only refinement1/0
but fail the unchanged independent encoding theorem3/1. No full891-control/
179-test or performance replay was included in that snapshot.
Actual outer word iteration now qualifies3d0c/5d0e at1070/0 with159 bindings.
Its exact result is canonical raw byte updating XOR independently weighted
lane contributions, with missing lanes zero and excess lanes ignored.
Canonical focus147/0 plus model termination2/0, native21 CRC tests and
qualified lint/formats pass. Nine controls pass2 equivalent1070/0,
5 incorrect1069/1, weighting1067/3 and paired first-lane1068/2.
All169 identities/1521 case hashes/100 unchanged proof hashes across two pairs
reconcile;3 genuine records are retained. Paired first-lane corruption passes
producer-only1/0 but fails the independent two-lane theorem1/1.
The actual little-endian identity is checked; the unchanged big-endian
intrinsic remains outside the qualified target, without an assumed contract.
No full900-control/native180-test or performance replay. Next, join the
actual braid row/accumulation and cached table producer, then aligned input
ownership, finalization and public dispatch. Generic cache support is not
silently replaced by an assumed table premise or a narrower public theorem.
The actual braid row now qualifies2eb1/21af at1074/0 with160 bindings.
Given the correct table row, it proves every lane's polynomial contribution,
incoming CRC preservation, eight-bit residual shift, cross-lane frame and
termination. The native compiler-workaround boundary is retained.
Canonical153/0, native22 CRC tests and qualified lint/formats pass.
Nine controls pass2 equivalent1074/0 and7 incorrect1073/1; all171 identities/
1539 hashes reconcile and3 genuine records are retained. The canonical
polynomial model is unchanged; this tranche has no paired model edits.
No full909-control/native181-test or performance replay. The actual default
cache producer, complete block accumulation and outer braid composition
remain the next connected obligations.
The actual default five-lane cache/getter now qualifies2265/2e57 at1077/0
with161 bindings. Short-input and scalar fold fallback routes supply it to the
same generic algorithm; internal4/5/6 test variants retain their cached
generators. Canonical156/0, native22 and qualified lint/formats pass.
Five controls pass2 equivalent1077/0 and3 incorrect1076/1;172 identities/
860 case hashes reconcile and3 genuine records are retained.
No new cache assumption, public API narrowing or runtime recomputation.
No full914-control/native181-test or performance replay. Next, compose actual
block prefetch/seed injection with complete row accumulation, preserving the
native row compiler-workaround boundary, then close outer braid/finalization.
Complete actual block composition now qualifies7e77/3748 at1090/0 with163
bindings. Canonical169/0, native23 default and separate host-supported AVX2
tests, lint/formats pass. Ten controls pass3 equivalent1090/0,6 incorrect1089/1
and paired seven-bit corruption1087/3. All175 identities/1750 case hashes
and104 unchanged proof hashes across2 pairs reconcile;3 genuine records
are retained. The actual row compiler-workaround boundary is preserved.
No full924-control/native182-test or performance replay. Next, close actual
outer typed-word iteration and lane merging, then aligned ownership/dispatch.
The complete actual typed-word braid loop and final lane merge now qualify
453b/a918 at1110/0 with164 bindings. Canonical189/0,24 native CRC tests on
default/host-supported AVX2, lint/formats pass. Eleven controls pass3
equivalent1110/0,7 incorrect1109/1 and paired first-lane corruption1105/5;
177 identities/1947 case hashes/106 unchanged proof hashes across2 pairs
reconcile, with3 genuine records retained. No full933-control/native183-test
or performance replay. Next compose prefix/suffix bytes, complements and the
actual default cache. An isolated aligned-wrapper probe finds `align_to`
unsupported by the pin; no assumed specification was added. Physical
representation/ownership and dispatch remain explicit open obligations.
Actual prefix/word/suffix, complement and default-cache composition now
qualifiese25a/4271 at1114/0 with166 bindings. Canonical193/0, native25
default/host-supported AVX2 and lint/formats pass. Ten controls pass3
equivalent1114/0,6 incorrect1113/1 and paired nonzero-seed corruption1112/2;
179 identities/1790 hashes/108 unchanged proof hashes across2 pairs reconcile.
Three genuine records are retained. No full943-control/native184-test or
performance replay. Physical `align_to` ownership/representation and
platform/public dispatch remain open; the safe-fragment theorem does not
assume those facts.

The bit-reader continuation starts with the actual synchronization drain:
discard the partial octet in least-significant-first order, preserve all
remaining whole octets, and drain no more than four bytes under the existing
32-bit sync-entry bound. The public recovery regression exposed a left/right
shift defect. This leaf is an S1/B1 prerequisite, not a proof of pointer
refill, parser state, Huffman decoding, or the bound at every real caller.

The next B1 theorem is an exact refinement of the actual buffered-word
operations: peeking preserves precisely the requested low bits and zeros
all others; consuming removes exactly a prefix of the available bit sequence;
byte alignment removes exactly `count % 8` bits. Count/shift bounds are
explicit premises. Peeking deliberately does not require the requested bits
to be available: the lazy Huffman loop checks entry availability separately.
Do not assume the word is zero above the available count. Fast refill caches
an additional, not-yet-accounted input byte in that region. Pointer/refill/
append correspondence and streaming state remain separate obligations.

The register-append/refill theorem now preserves exact word/count
and byte-advance accounting for every supplied byte/read word under capacity
bounds. Its bit-sequence concatenation clause is conditional on cached upper
one-bits agreeing with the appended input. Real pointer/refill callers must
establish that compatibility, not assume all upper bits are zero.
Bulk refill's XOR-derived byte increment must equal `(63-count)/8`, with
final count exactly `old_count + 8*increment` in 56..63. This does not prove
the unsafe eight-byte read, input identity or pointer bounds.

The next state join uses a ghost pending-input bit sequence. Every upper set
cache bit must agree with that input; upper zeros need not have been read.
Actual consume/alignment preserve this invariant, and actual byte/full-word
append derive OR-compatibility from the incoming input prefix and preserve the
remaining pending suffix. These joins are checked under explicit input-identity
premises, not yet established by the actual pointer reader. The actual
unused-byte register update also proves exact whole-byte count, retained partial
octet and cache clearing.

The actual `need_bits` byte loop is now a same-source safe slice-input kernel.
An independent octet-to-bit interpretation composes with actual append to
prove exact success/exhaustion, minimum byte consumption, complete partial
register state, cached unread suffix and termination. Capacity and cache/input
identity are explicit entry premises. The next missing reader boundaries are
the native unsafe slice/pointer adapter, `pull_byte`/bulk-read identity,
pointer rewind, slice-update transitions and parser establishment of these
premises, not the extracted input loop itself.

The actual bulk-refill producer also now interprets eight actual input octets
in low-first order and composes that verified word with register refill.
Its exact count/advance/raw-word/cache/whole-stream contract does not rely on
a supplied read word or an assumed endian-conversion primitive. Native and
proof modes share a checked octet packer; the native unsafe slice/pointer
adapter and performance qualification remain separate obligations.

The actual code-length header field now composes that input loop with
numeric three-bit interpretation, the RFC permutation write and consumption.
Success and exhaustion both have exact byte/header progress, storage/raw-word
frames and unread-stream conservation. The real `Mode::LenLens` uses this
same helper through a native pointer adapter.

The actual `Mode::Table` count predecessor now uses a shared `read_counts`
body. Its theorem quantifies over every count 0..64 and coherent pending
input, and proves exact extraction of successive 5/5/4-bit raw fields,
all-or-none tuple readiness, minimal byte consumption, partial registers,
cache and unread-stream conservation. A recursive low-first binary numeral
defines the mathematical meaning independently of machine masks; induction
connects it to the real peeks. Fixed bounds and a fourteen-Boolean fixture
challenge paired code/model errors. Raw HLIT values 287/288 and HDIST 31/32
are intentionally representable; the existing parser guard is unchanged.
This does not settle the HDIST compatibility question or prove the native
pointer adapter and all parser-entry premises.

The actual complete header-input loop now preloads a bounded target of at
most 57 bits, then composes actual field reads over its preserved pending
input suffix. Whole-octet rounding is proved to fit in 64 bits for every
initial count 0..64. The loop maintains every wire field, full storage frames,
exact minimal byte consumption, partial exhaustion, raw word/count,
cache/input coherence, the complete unread stream and termination. This
changes internal pull timing but not returned state: three-bit header values
have no intervening syntax-error check. No runtime clone is used.
The next actual `read_code_length_table` producer now connects this exact
prefix to padding/constructor invocation. Its independent `length_header`
view maps the source bits directly into wire positions and omitted zeros.
The complete contract covers exact input readiness, minimum advancement,
partial header state and untouched table/workspace on exhaustion, every
constructed outcome, raw registers/cache/unread stream and all storage tails.
The real `Mode::LenLens` calls this combined body, not a proof-only producer.
Pointer-adapter and parser-entry premises remain open, as do the retained
header snapshot and actual `CodeLens` decode/repeat/refill transitions. These
helpers do not prove the full parser or chunked public-API transitions.

The next `CodeLens` boundary is the actual lazy lookup/pull predecessor.
For a root of 1..7 bits, derive every active entry's positive bit count and
root bound from the constructor result, including its empty-tree invalid
entries. Prove that lookup returns immediately without prefetch when its
entry is already available, otherwise reads exactly one byte when supplied
or reports exhaustion without changing registers. A byte suffices because
the entire root fits in seven bits. The ready entry must equal actual lookup,
carry the canonical meaning when the table represents a complete tree, and
require no more bits than are buffered. Preserve the whole unread stream and
cache; consume no code bits yet. Then connect direct/repeat consumption and
error precedence using a retained ghost code-length alphabet. These are
separate joins; the lookup theorem alone is not full `CodeLens` verification.

The repeat-extra input stage now has a shared actual parser body, reused
by all three native repeat branches. Its independent RFC model defines
two/three/seven-bit low-first values, and a separate pinned baseline policy
defines partial commits and first-error precedence. Establish complete
`NeedInput`, `MissingPrevious` and `Value` outcomes: code/extra bits remain
pending on truncation; the repeat-16 error consumes only code bits, after
checking full availability; successful parsing consumes both. Preserve
minimal byte advance, exact raw/cache/whole-stream state and both empty and
populated caches for every count. Qualification must challenge paired
production/model widths against fixed bounds and field/commit fixtures.
Actual `read_repeat_lengths` now composes this actual producer with existing
repeat expansion. Its independent transition and fixed fixtures distinguish
input suspension from missing-previous/overrun errors, pin exact fit versus
one-short capacity, and retain every error's array/progress and bit frames.
The real native repeat branches use this join. Its 377/0 frozen acceptance
and native gates pass; all twelve focused controls pass, including the paired
production/model error caught only by the unchanged independent fixture.
The original 187-control replay aborted on resource-contaminated incorrect
byte-reporting rejection and is not accepted. The actual field reader now
establishes its returned tuple's exact byte count before its raw/stream
witnesses; its expansion caller establishes the matching scalar boundary.
Next include actual opcode lookup and direct writes, then retain the header
alphabet while scratch lengths are replaced.
This staged result must not be presented as complete opcode provenance,
whole-parser error precedence or the streaming theorem.

For the next lookup-to-symbol join, interpret the actual source prefix
against the canonical code-length alphabet, not an assumed decoded opcode.
The actual reader now transfers root-entry meaning from its raw register
to that source through three numeric/entry/readiness bridges, proving
source-code meaning on success and absence of a full code on suspension.
An independent literal RFC 3.2.2 eight-symbol assignment/wire fixture and
native actual-constructor/reader oracle qualify the interpretation.
Fresh 382/0 acceptance and native gates pass; all fourteen focused controls
pass, with both wrong source models caught by unchanged source/RFC obligations.
The original 193-control replay aborted on an omitted-padding mutation:
intended precondition failures were contaminated by constructor resource
exhaustion. Profiling and an unchanged-limit, function-local isolated
constructor prover removed that contamination. Final fresh 382/0 acceptance
and native gates pass, and all five affected equivalence/accounting/padding
controls reject or verify as intended. A new complete 193-control replay is
tied to that snapshot subsequently stopped at the wrong parsed-repeat-value
mutation: intended value rejection was contaminated by resource exhaustion.
An explicit proof of the actual peeked value and bound now precedes consumption
and raw/stream witnesses. The first focused replay then exposed independent
false-bound rejection exhausting the reader's proof search. Reader isolation
and scoped bound assertion alone did not resolve it and are not accepted
repairs. Profiling identifies sequence/numeral/raw-state quantifier expansion.
Selective opacity of the unchanged repeat-value definition, revealed only
at the actual numeric cut and independent fixtures, resolves the targeted
failure; remove the ineffective reader-isolation attribute.
The models and contracts remain unchanged. The final affected sixteen controls
and complete 193-control replay now pass and are reconciled with their own
fresh 382/0 frozen acceptance and all current source identities. The failed
intermediate runs remain unaccepted. See
`verification-results.md` for exact identities and acceptance status.
Retain the alphabet before output overwrites `lens`; the
constructor must establish the table relationship. Do not silently exclude
the constructor's successful empty-tree case: its two invalid entries are
not a canonical nonempty alphabet. Preserve the baseline transition there
and show why completed header decoding cannot pass the end-of-block-code
check. Join direct writes and repeat parsing/expansion, frame the table and
scratch tails, then induct on remaining output lengths for the actual loop.

The symbol-step contract must also compose exact raw loads across lookup
and repeat-field input, not just conserve the abstract bitstream. Derive
minimal combined byte advancement from no-prefetch lookup and the remaining
field width; distinguish no complete code, truncated extra field, missing
previous, overrun and successful direct/repeated writes. Frame every error's
lengths/progress and preserve the original source through both fills.
Establish the raw-load bridge independently first: filling `A` bits at count
`c`, then `B` bits at count `c + A.len()`, equals one fill of `A + B`, with
explicit capacity bounds and all 64 raw bits retained. Include empty fills
and count 64 without introducing a shift by 64. Lookup consumes no code bits,
so both loads precede the single modeled code/extra-bit shift. Separately
prove that a successful zero/one-byte lookup advance followed by a minimal
remaining fill advances exactly the minimum needed for the complete field,
capped by available input. Neither identity may assume zero upper cache bits.
Only after these bridges and the source-prefix/repeat prerequisites are
accepted should the actual symbol-step consume their contracts.
The three model-level bridges are now proved at the 385/0 candidate:
`filled_word_composes`, `needed_bytes_after_prefix` and
`capped_fill_after_prefix`. Their focused/full qualification is tracked
separately. The actual lookup must still establish that its prefix advance
does not exceed the complete field's minimum; metadata alone does not prove
canonical prefix stability for an arbitrary table. These foundation lemmas
do not discharge the actual symbol-step or persistent-alphabet caller.
The next missing producer contract is exact minimal input for the selected
code, not just for the initial table index. Under the canonical table relation,
prove that a post-refill entry fitting the old count would force the old
lookup to have returned the same ready entry, contradicting refill. Derive
the common low-word projection from the actual fill witness, including count
zero, rather than assuming it. Retain the successful empty-tree case: its
constant one-bit invalid entries supply the corresponding accounting directly.
That actual producer contract and projection bridge are accepted at the
386/200 snapshot, including unconditional root-1 accounting, without changing
entry premises or runtime behavior. Qualification remains tied to that
snapshot's own sources. The next actual symbol-step must still compose both
fills, derive opcode/value provenance, preserve alphabet and table/array frames,
and distinguish all suspension/error/partial-consumption outcomes.
An independent bounded Python C-zlib 1.3.1 fixture pins the empty-alphabet
continuation policy: raw DEFLATE `05 00 00 00` followed by 31 zero octets
suspends without output; an empty retry also suspends. The next zero octet
rejects with `invalid code -- missing end-of-block`. All three split schedules
`(35)`, `(4, 31)` and `(4, 8, 23)` agree. The 29-bit header leaves 251 one-bit
zero lengths at byte 35; byte 36 supplies the remaining seven of 258 lengths.
This baseline error-timing evidence now also has an ordinary Rust public FFI
regression, including exact counters, cached-bit counts, null/empty retries
and untouched output. It is not a valid canonical-tree interpretation or a
proved streaming caller.
At the public continuation boundary, `BitReader::update_slice` retains the
raw word rather than masking cached bits. Do not silently require callers
to preserve unconsumed input contents: prove the appropriate boundary
invariant, including the fast path's common `return_unused_bytes` exit and
the slow paths' preservation, before re-establishing the incoming cache
premise for replacement slices. That native caller proof remains open.

The next lookup-to-symbol candidate now verifies at 400/0 and is native-used.
The actual `read_length_symbol` calls the actual lookup, then the actual
`read_selected_length_symbol` dispatcher; its full source-prefix transition
joins direct writes or repeat parsing/expansion, both raw loads and exact
minimum accounting. A successful step strictly increases `have`.
The original monolithic proof exhausted its budget; actual-function and
semantic-bridge decomposition resolves it without raising limits.
Fresh acceptance/native gates and fourteen focused controls pass.
The first full replay stopped on resource exhaustion in an equivalent paired
repeat-width control. Scoping its numeric-field/sequence proof inside the
existing scalar-value assertion repairs that failure without changing the
executable sequence, contracts or limits. The next full replay reached the
last new symbol control, whose intended rejection was contaminated by resource
exhaustion in the unchanged header-wire loop. Supported prover isolation for
the selected-symbol dispatcher removes that contamination in the focused
reproduction, at unchanged limits. All ten new symbol controls and four
repeat-width controls now pass together on the fresh 400/0 candidate.
Its complete 210-control replay now passes and is fully reconciled against
its own frozen `c355` source: 32 equivalent 400/0, 157 incorrect 399/1,
14 incorrect 398/2, five incorrect 397/3 and two incorrect 396/4.
All 51 baseline/current/frozen identities, 10,710 final case-input identities
and unchanged independent proof inputs in all nine paired controls match.
This actual symbol-step prerequisite is accepted at 400/210. The actual bounded
`CodeLens` loop is now also accepted, as described below, with induction on
`total - have`, source/drop/input suffix composition and stopped-error frames,
retaining one original alphabet through scratch-array overwrites. No trace
assumes supplied parsed symbols or replaces the original alphabet per iteration.
The actual missing-EOB caller is being qualified as described below; public
continuation and unsafe pointer premises remain separate unproved joins.
An independent 94-bit valid fixture for that loop is
`05 c1 85 00 00 00 00 00 20 7f ea 26`: two symbol-18 runs encode
255 zero lengths, a direct one sets literal 255, and repeat 16 starts at
combined index 256, filling EOB 256 and both distance lengths with one.
C-zlib 1.3.1 accepts empty output and reaches EOF only at the final byte for
all twelve chunk sizes. This fixture now runs in the ordinary Rust public
regression across those same chunk sizes and null-input retries.

The actual native-used bounded loop now verifies at 419/0, with 56 production
and 59 explicit proof/requirement bindings. Its ghost path couples each original
alphabet/source transition to the same physical word/count/input state and
exact OR/shift, rather than allowing unrelated semantic/register witnesses.
It preserves successful partial prefixes on suspension/error and retains
the original table/alphabet meaning through scratch overwrites without runtime
clones. Independent complete/repeat and suspended/overrun model fixtures and
an empty-path missing-EOB theorem supplement the public regression.
Native/package/MSRV/qualified lint/format gates pass on its exact inputs.
Focused sixteen and complete 221-control qualification pass on its own frozen
`bab336` acceptance: 34 equivalent 419/0 and 187 incorrect controls rejected.
All 54 input identities, 11,934 final case-input identities and unchanged
independent proof inputs in all ten paired controls reconcile.
A duplicate control-name collision in the initial focused attempt was caught
during provenance review, not accepted, and repaired with unique naming and a
checked rejection guard.
The actual native-used loop/EOB caller and message selector now verify at 427/0,
with 58 production and 62 explicit proof/requirement bindings. Distinct
NeedInput/InvalidRepeat/MissingEob/Complete outcomes preserve first-error
precedence, existing native messages/timing, arrays/progress and exact
raw/cache/byte/stream accounting. Completed empty-alphabet rejection derives
from the independent empty-path theorem, not a supplied EOB predicate.
Independent complete-zero/nonzero-EOB and stopped-field model fixtures accompany
a native regression for all four outcomes and exact partial frames.
All native/package/MSRV/qualified lint/format gates and sixteen focused controls
pass on its own frozen `d3b3` source. All 54 input and 864 final case-input
identities reconcile, with independent proofs unchanged in all five paired
controls. The paired wrong EOB value preserves executing-check/model/local-
contract agreement but fails the independent empty-alphabet theorem and EOB
fixture. The complete 233-control replay now also passes: 36 equivalent 427/0
and 197 incorrect controls rejected. All 54 input and 12,582 final case-input
identities reconcile, with independent proofs unchanged in all twelve paired
controls. This caller is accepted at its own frozen 427/233 source.

The next H1/H2 join must execute the real code-length input/table constructor
and then the decoded-length/EOB caller on its exact remaining input, in one
same-source native-used function. Its theorem distinguishes suspension while
reading the alphabet, invalid alphabet construction, and constructed-table
decoded-length outcomes. The alphabet must be the actual nineteen produced
lengths before scratch overwrites, not an arbitrary supplied table premise.
Compose both exact byte advances, raw states, dropped-bit coordinates, storage
and table/work frames; reset decoded progress only after successful construction.
Retain an intermediate state tying the canonical wire-field interpretation and
constructor result to that same alphabet and the subsequent loop's source.
Native `LenLens`/`CodeLens` continuation, error precedence and messages must remain
unchanged. Cross-call pointer/cache/original-alphabet persistence and the full
public mode/exit theorem remain separate.

This actual native-used constructor/decoder composition now verifies at 435/0,
with 59 production and 66 explicit proof/requirement bindings over 57 inputs.
The three typed phase outcomes and one shared intermediate state connect the
real wire alphabet, table/work construction and subsequent loop source/state,
with exact global/local byte/drop accounting and no runtime alphabet clone.
Independent empty-alphabet construction/suspension and native partial/error/
missing-EOB cases supplement the prior public fixtures.
Fresh `cbb6` acceptance passes 434/0 and all native/package/MSRV/qualified
lint/format gates pass on that exact source. Explicit raw-fill witnesses and
immediate canonical reset/actual byte-result bridges repair trigger sensitivity
and resource contamination without weakening any domain, contract or limit.
All seventeen focused controls pass; all 57 own source identities and 969 final
case-input hashes reconcile, with independent proofs unchanged in all six paired
controls. The paired wrong reset rejects solely in the independent fixture.
Aborted replays are not qualification evidence. The complete 245-control replay
aborted on resource contamination in the older constructor-result clobber case.
An immediate zero-index entry/opcode proof at the real constructor's return
boundary decomposes its existing meaning without runtime or contract changes.
Fresh `ad1a` acceptance and native/package gates pass; all eighteen focused
controls pass, including that constructor mutation. All 57 own identities and
1,026 final case-input hashes reconcile; independent proofs remain unchanged in
all six paired controls. Its next complete replay aborted on resource
contamination in the nondecreasing constructor variant. The identical
`total - processed` ranking is now a named internal spec with a separately
verified strict-descent arithmetic step, called by the actual loop with premises
from real symbol advancement. Constant/equivalent ranking mutations now target
that actual ranking definition and fail/pass respectively. Fresh `3602`
acceptance passes 435/0, and native/package gates pass. All twenty focused
controls pass; all 57 own identities and 1,140 final case-input hashes reconcile,
with unchanged independent proofs in all six paired cases. The complete
246-control replay passes at `controls-d3d232e2990749c69e27ad15322639f0`;
all 57 own live/acceptance/frozen/baseline identities and 14,022 final case-input
hashes reconcile, with all independent proof inputs unchanged in all fourteen
paired cases. **435/246 is accepted at its own frozen `3602` source**, not a
whole-parser or whole-library proof.

The next producer join is the actual fourteen-bit
HLIT/HDIST/HCLEN reader, its native profile check and this alphabet/header
caller. Establish exact NeedCounts/InvalidCounts/Alphabet outcomes, preserve
the raw 257..288, 1..32 and 4..19 field interpretations, and name the inherited
`nlen <= 286 && ndist <= 30` check as compatibility policy, not RFC text.
Only that executed check may establish total 258..316 and target 4..19 for
the following caller. Reset progress only after profile acceptance, retain
parsed counts across alphabet suspension, and compose all consumed-byte,
dropped-bit, raw/cache/source and storage coordinates through one actual
intermediate state. The independent fixture must distinguish truncated counts,
out-of-profile counts and accepted counts followed by alphabet suspension.
Do not treat the existing private total-257 fixture as a public count/header
witness. The unresolved RFC distance-count policy remains a separate gate.

This join is now implemented in the native-used `read_dynamic_header` and the
Table/LenLens/CodeLens consumer. Fresh `c4b2` verification passes 441/0. One
actual count-stage state supplies the remaining input, zero progress and
derived ncode/total to the existing alphabet/header caller; all cumulative
byte/drop/raw/cache/stream and storage frames compose. The independent
13/14-buffered-bit fixture checks reset/phase precedence within actual storage
bounds. Raw RFC count interpretation and narrower compatibility policy remain
separate. Native132 and all established native/reference/MSRV/qualified lint/
format/77-file package gates pass. All twenty focused controls pass at
`controls-f1239c1be13d4094b7ae2cd7a7f4f75f`; all 60 own source identities
and 1,200 final case-input hashes reconcile, with all eleven independent proof
inputs unchanged in each of eight paired controls. The paired wrong profile
rejects solely in the fixed independent compatibility-boundary proof.
All 258 complete controls pass at
`controls-ce0ec6d3943044eba6ffa5b847b8bae2`; all 60 own source identities
and 15,480 final case-input hashes reconcile. All eleven independent proof
inputs remain unchanged in each of sixteen paired cases. **441/258 is
accepted at its own frozen `c4b2` source**, not as a whole-parser theorem.

The next general-constructor join is the actual subtable allocation/root-link
transition. Establish one shared old/new layout, exact capacity rejection with
no table write, successful root-cell metadata and complete outside-cell frame.
The installed absolute offset and width must describe the same adjacent region
returned by the actual width/allocation producer, not an independently supplied
pointer. Prove mathematical second-level indices stay within that region,
including nonzero prior-subtable offsets. Independent boundary fixtures must
challenge absolute-versus-relative offsets and rejection side effects.
This is a representation/allocation bridge, not yet canonical decoding:
the outer constructor must still connect canonical prefixes, root-link
selection, replicated leaf meanings and fixed-limit sufficiency.

This join is now implemented in the native-used `layout::advance_and_link`.
Fresh `7049` acceptance passes 445/0, with 61 production/71 proof bindings and
60 live/frozen input identities reconciled. The same actual allocator produces
the checked link fields and rejection state; all outside-cell frames compose.
The mathematical index theorem does not yet refine a native lookup, and
full-buffer containment and the general outer-loop premises remain open.
An independent sixteen-cell fixture pins nonzero absolute offsets, wrap and
rejection side effects. Native135/extracted135 and all established native/
reference/MSRV/qualified lint/format/77-file package gates pass. All 269 names
and 294 anchors preflight uniquely. All twenty-one focused controls pass at
`controls-480e806e99d940efa4bd6931bfea04f1`; all 60 own identities and 1,260
final case-input hashes reconcile, with all eleven independent proof inputs
unchanged in each of four paired cases. The coupled offset defect rejects
only the independent index-bound and fixed-fixture proofs.
All 269 complete controls pass at
`controls-3692b57a4bb04413bcfd224ae9f285b4`; all 60 own source identities
and 16,140 final case-input hashes reconcile, with all eleven independent
proof inputs unchanged in each of eighteen paired cases. **445/269 is
accepted at its own frozen `7049` source**, not as a general-constructor proof.

Next connect the actual distance-subtable mask/shift/index calculation to
the independent mathematical `subtable_index`. Preserve lazy lookahead:
selection itself consumes no input/bits and does not assume sufficient
available bits; the enclosing loop still establishes readiness before
committing drops. Derive conditional region bounds from the same
allocator-produced link, including high cached bits and a nonzero prior
subtable offset. Native hot/cold distance consumers must execute the proved
index kernel without changing refill, error or bit-drop order. The
constructor/public-state premises, canonical leaf meaning, actual table read
and full streaming theorem remain separate joins.

This index join is now implemented in the native-used `lookup_subtable_index`
and both slow distance consumers. Preceding `f44e` acceptance passes 449/0, with
62 production/73 proof bindings and 60 live/frozen input identities reconciled.
The actual peek/mask/shift/base equals the mathematical index for all raw words,
without an available-bit premise, and the same allocator link supplies
conditional region bounds. The literal/length and fast-loop paths are unchanged.
An independent unequal-width/high-word/full-offset fixture and native
constructor/index oracle check the coordinates; no public-stream witness is
claimed for the private maximum-offset endpoint. Native136/extracted136 and all
established reference/MSRV/qualified lint/format/77-file package gates pass.
A test-only identity-operation lint repair has distinct preceding positive/
failed-native provenance. All 279 names/308 anchors preflight uniquely;
all twenty-three focused controls pass at
`controls-e5e5584d698f4769abdafb6e55a0b345`. All 60 own source identities and
1,380 final case-input hashes reconcile, with all eleven independent proof
inputs unchanged in each of four paired cases. A coupled code/model/local-
contract missing-base mutation rejects only through the unchanged independent
link-bound and two fixed-fixture obligations. The first complete 279-control
replay at `controls-250ebd2001e94ea399c42b4896eb8b9b` aborted on resource-
contaminated omission of the actual alphabet constructor. It is not accepted.
Immediate progress/padding/result checkpoints and a function-local isolated
prover now decompose that unchanged call contract without execution/domain/
contract/limit changes. Fresh `ca8d` acceptance passes 449/0 and all native/
package gates pass. The original omission rejects 448/1 at
`controls-af188eabac8047c5849bc1c7095def71`; all 60 own identities and 60
final case-input hashes reconcile. All twenty-nine expanded focused controls
pass at `controls-dc4d27d4b4f443bb8540b93085baab7d`; all 60 own identities
and 1,740 final case-input hashes reconcile, with all eleven independent proof
inputs unchanged in each of four paired cases. All 279 complete controls pass
at `controls-9ba84c4bc72746ec8d0b35333685660a`; all 60 own identities and
16,740 final case-input hashes reconcile, with all eleven independent proof
inputs unchanged in each of twenty paired cases. **449/279 is accepted
at its own frozen `ca8d` source**, not as a general-constructor theorem.

The real general constructor's preparation-stage candidate now joins Codes, Lens
and Dists: classification/stable sorting, exact empty fallback, clamped
requested root, actual table parameters and fixed root-capacity policy.
Quantify over all requested `usize` widths, length values 0..15 and histogram-
representable populations, not just the code-length alphabet. Invalid/empty
input must preserve workspace; capacity rejection occurs after sorting and
must preserve the table while retaining that sorted workspace and its suffix.
Ready must supply the same actual histogram, root allocation and selector
metadata consumed by the existing constructor loop. Name 1332/592 as baseline
table-capacity policy, not RFC requirements. Do not equate that policy check
with actual supplied-slice containment or general canonical table semantics.
The actual typed producer, scalar clamp/capacity decisions and existing root-only
caller pass fresh unrestricted454/0 at
`acceptance-e08dfd21febf4034834d24dc48e4ef9d`, with 65 production/
75 proof bindings and 63 inputs. Native/extracted138 and all established gates,
including package78, pass. All295 names/327 anchors preflight. The preceding
focused35 aborted on a capacity mutation's intended failure plus resource
exhaustion. Extracting the actual scalar capacity decision preserves execution,
domains, contracts and limits while removing irrelevant array context from
that policy obligation. All four targeted policy controls pass at
`controls-1a3e3f664dad47e39e7476359f296ecc`, with63 own identities/252 final
hashes and24 unchanged independent proof hashes in two paired cases.
The preceding453/0 focused35 replay aborted on resource-contaminated rejection
of a wrong root clamp. Actual clamping is now a separate native scalar kernel;
the array-rich preparation body uses a function-local isolated prover, without
execution/domain/contract/resource-limit weakening. All sixteen focused controls
pass on fresh454/0 at `controls-dfa0c4bac2ed4f5699da595eeaeee72d`: two equivalent
454/0 and fourteen incorrect453/1. All63 own identities/1008 final case-input
hashes reconcile; all twelve proof inputs remain unchanged in three paired
cases (36 hashes). Coupled code/model clamp/capacity mutations reject only
unchanged independent fixtures. All295 complete controls pass at
`controls-f6958bc6da144988ac1b9665b0a3156b`, with all63 own identities/
18585 final case-input hashes and276 unchanged proof hashes in23 paired cases.
**454/295 is accepted at its own frozen `e08d` source.**

The actual entry-maker/replicator candidate now joins the real constructor
loop for all alphabets and root/subtable leaf widths. It preserves the same
produced entry, replication geometry, complete outside-cell frame, layout
and returned prior-region size. Fresh463/0 at
`acceptance-2c1ef82382f14b4d9bab6c60a53131cb` has66 production/79 proof bindings
over66 inputs; native/extracted140 and all established gates/package79 pass.
The first focused25 aborted on a resource-contaminated root-clobber assertion.
Opaque full-result semantics plus checked scalar/root projections preserve
the entire contract without resource-limit/domain changes. All three targeted
projection controls pass on907e; its focused25 then aborted on a resource-
contaminated ranking-lemma rejection. The same loop metric is now opaque at
callers and explicitly revealed in its checked decrease lemma, with no change
to its definition, the loop expression or resource limits. Four targeted
ranking/projection controls pass and reconcile on precedingb499. A native
constructor-input witness now reaches the independent nonzero-base fixture
with a complete twenty-six-symbol literal tree, including EOB, and checks
the root links and table/work suffixes. It is not a public-stream witness.
On preceding9241, all25 focused controls pass at
`controls-7e3ee1d2537743de8cec9f7a508d83d6`:
four equivalent461/0, twenty-one incorrect460/1,66 own identities/1650
final hashes and39 unchanged proof hashes in three paired cases.
Its full311 replay at `controls-27546c864f5e48eaa6a84a7b35540314` aborted
on the paired clamp mutation: the intended independent boundary failure was
contaminated by parent-constructor resource exhaustion. The unchanged clamp
model is now opaque at callers; scalar/boundary proofs reveal it, and a checked
upper-bound lemma supplies the actual root-only caller. No domain/contract/
control/resource-limit weakening. All eight targeted controls pass at
`controls-153e6964e43849fb8ad1ad472b80f392`: two equivalent462/0,
six incorrect461/1,66 own identities/528 final hashes and26 unchanged proof
hashes in two paired cases. Coupled clamp/base mutations reject only their
unchanged independent fixtures. That source's focused41 at
`controls-51fb9ff22e304c9dbccdcda9aba17db7` aborted on an equivalent paired
literal-capacity edit with constructor resource exhaustion. The unchanged
capacity-policy model is now also opaque, revealed in its scalar and independent
boundary proofs; a checked universal CodeLengths-capacity lemma supplies the
actual constructor without the other alphabets' thresholds. No domain/contract/
control/resource changes. All41 focused controls pass at
`controls-e780f394dc0e4bbcbe514b82021f70d3`: six equivalent463/0,
thirty-five incorrect462/1,66 own identities/2706 final hashes and78 unchanged
proof hashes in six paired cases. Coupled clamp/capacity/base mutations reject
only their unchanged independent fixtures. All311 full controls pass at
`controls-4232d1134e134781b57d43207a69c30f`, with66 own identities/20526
final hashes and325 unchanged independent proof hashes in25 paired cases.
**463/311 is accepted at its own frozen2c1e source.**
Then extend the root-only loop to alphabet-aware
canonical meaning, including the accepted incomplete one-bit hole, while
retaining the existing exact code-length theorem. The general subtable loop,
fixed-capacity sufficiency and actual public parser/decoder premises remain open.

The H1 path now joins actual histogram production, binary-prefix space,
length classification, offset generation and stable symbol sorting.
These are not a Huffman decoder proof:

| H1 step | Current boundary |
|---|---|
| Histogram and metadata | Checked for <=65535 lengths, each <=15; zero lengths are unassigned |
| Prefix-space arithmetic | Checked for every 16-entry `u16` histogram, including exact failure |
| Classification caller | Actual producer/checker join checked, with complete-code flag and one-bit exception |
| Offset generation and stable symbol sorting | Checked actual loops; accepted classifier supplies the histogram premise; exact stable ranks, all assigned symbols covered, untouched workspace suffix |
| RFC canonical assignment model | Checked histogram agreement, declared-width bound and normative eight-symbol example |
| Normalized successor and word reversal | Actual kernels and caller checked for every cursor and lengths 1..15; root-only constructor maintains the sequence invariant |
| Table-entry replication | Actual loop checked for every entry under prefix/space premises; exact replicated cells, complete slice frame and termination |
| Actual root-only code-length constructor | Checked exact outcomes, canonical replication, root/used counts, bounds, termination and unused table/workspace frames under explicit root-only premises |
| Normalized canonical interval partition | Checked pairwise disjointness/bounds and, for complete exact histograms with sorted workspace, existence/uniqueness for every integer in `[0, 2^32)` |
| Low-bit table-prefix bridge and root-only returned-table meaning | Checked reversal totality/truncation, prefix uniqueness/coverage, exact root-cell entries and lookup meaning for every complete `u32` word |
| Actual dynamic-header wire writes, zero padding and constructor caller | Accepted exact permutation, bounded values, read-prefix/tail frames and complete constructor outcome; actual parser/reader premises remain open |
| Actual direct/repeat decoded-length expansion | Accepted exact writes/progress, count bounds, previous-length handling, failure frames and termination |
| Root lookahead completion stability | Accepted mathematical proof under returned-table meaning and available low-bit agreement; actual refill loop remains open |
| Actual buffered peek/drop/byte alignment and code-length table lookup | Accepted exact bit-sequence and actual canonical lookup composition; pointer/parser invariants remain open |
| Actual HLIT/HDIST/HCLEN input producer | Fresh exact raw values, complete success/exhaustion state and accounting; focused/full mutation qualification tracked separately |
| General subtable replication and real parser/bit-reader decoding | Open |
| Actual parser premises, symbol decoding and exact error/state joins | Open |

For sorting, the mathematical position of an assigned symbol is the number
of symbols having a smaller positive length plus the number of earlier
symbols with the same length. `before` sums histogram buckets independently
of the production loop; `count_before` counts qualifying input symbols.
Their equality connects actual offsets to input multiplicities. Bucket-entry
contracts and strict occurrence-rank lemmas establish stability and coverage,
not merely sorted lengths or successful writes. The actual
`analyze_and_sort_lengths` caller proves that accepted lengths are sorted and
empty/invalid inputs leave the entire workspace unchanged. Its workspace
premise applies only to accepted input and requires the nonzero population,
not the full input length.

The canonical model uses unbounded mathematical occurrence counts for RFC
1951 3.2.2's first-code recurrence, independently of machine histogram storage.
The histogram agreement and code-space partition relate this model to the
accepted producer. The actual successor adds `2^(32-length)` modulo `2^32`;
the actual word-reversal kernel maps every output bit to input bit `31-index`.
Its actual `next_code` caller composes both results. The classifier now proves
the initial remaining-count/bucket/canonical-cursor state. The actual
`advance_symbol` joins the successor to one-symbol consumption, preserves the
canonical sequence across empty buckets, and stops exactly at the assigned
population. The actual root-only constructor now maintains this state through
entry creation, replication and exact outcomes. The general constructor must
extend it through subtable allocation and root links, then establish complete
table semantics and decoding.
No standard-library `reverse_bits` contract is assumed: the runtime now uses
the same explicitly proved five-stage word permutation as Verus.
The eventual dynamic-parser invariant must retain a ghost snapshot of the
nineteen code-length alphabet lengths: `Mode::CodeLens` overwrites that same
scratch `lens` storage while continuing to use the constructed table.
The growing decoded prefix must separately track the combined literal/distance
length sequence; repeats may cross that alphabet boundary. Bit availability,
drop/refill offsets and error timing are still separate obligations.
Alignment is preserved by the actual successor and weakening to a longer code
length; reversing an aligned cursor produces a value within the declared
code width. A shifted-code bound connects that width to the subtable prefix.
The actual replication loop fills precisely the matching-prefix cells and
preserves every other table entry, conditional on its region fitting the
provided slice. The root-only constructor discharges those dimensions,
prefix, capacity and semantic-entry premises together; the general subtable
constructor remains open.

The actual lookup-table selector and entry maker now prove entry-field meaning:
direct symbols, literals, EOB, RFC length/distance bases and extra-bit counts,
and reserved-operation flags. The normative base/extra definitions use grouped
integer/power formulas, not production arrays. The actual subtable-width
lookahead and its region-allocation/capacity join now establish the first
stopping depth, exact adjacent regions, used
accounting and the inherited per-kind capacity decisions. Replication derives
its region bounds from this live-region invariant. The real constructor now
connects the cursor/count transition, entry meanings, layout and exact
replication frame in one outer-loop invariant for the root-only code-length
domain. Explicit premises are at most nineteen lengths in 0..7,
`maximum_length <= bits <= 7`, fitting root capacity and accepted-population
workspace. The theorem covers empty/invalid/accepted outcomes, excludes
capacity failure, and proves exact canonical replication plus unused-cell
frames. A separate normalized canonical interval theorem now proves
cross-depth/same-bucket separation, bounds and complete existence/uniqueness
using depth induction and quotient/remainder selection through the sorted
workspace. The low-bit join is now checked: a constructive erased reversal
witness, exact truncation/alignment and mask/modulus lemmas connect canonical
intervals to matching prefixes. Last-writer induction establishes each
returned root cell's unique symbol and exact bit count; root-width remainder
projection extends this meaning to every complete `u32` input word. The
actual constructor guarantees this returned-table relation in its restricted
code-length domain. This is not a proof of actual bit-reader consumption,
truncation handling or repeat interpretation. Next extend the actual
constructor beyond that domain, through subtable links, and prove fixed-limit sufficiency rather than
assuming the historical exhaustive search. Subsequent extra-bit parsing,
reserved-symbol error propagation and complete decoding are separate joins.

The agent-authored mathematical interpretation needs independent human
RFC/model review. The solver does not establish that the model captured prose.
No assumptions, admissions, project-owned external bodies, blanket termination
opt-outs, or alternate proof-only executable algorithms are permitted to close
missing joins. Rust standard-library contracts, Verus/vstd, rustc and Z3 form
the documented trusted foundation.

Retain existing platform CI, differential tests, conformance fixtures, fuzzing,
package-extraction/MSRV tests, memory/FFI review and performance qualification.
Proofs do not imply absence of exploitable bugs, resistance to decompression
bombs, allocator correctness, constant-time behavior, or whole-program
concurrency guarantees. Report a suspected private-helper defect separately
from a confirmed public-input bug; severity requires demonstrated impact.
