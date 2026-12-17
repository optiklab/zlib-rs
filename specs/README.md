# RFC/model audit map

This is an agent-assisted formalization of RFC 1950 (May 1996), version 3.3,
CRC semantics from RFC 1952, version 4.3, and selected bit-order/prefix-tree
arithmetic from RFC 1951, version 1.3.
Independent human review of requirement/model fidelity is **outstanding**.
Proof success does not establish that the RFC was interpreted correctly.

## Reading the RFC comments

Each `spec fn` has a nearby comment with the format, RFC number, section,
and property that it models. This includes specification helpers in production
source files, proof files, and experiments.

| Format | Reference |
|---|---|
| zlib | [RFC 1950, version 3.3](https://www.rfc-editor.org/rfc/rfc1950.html) |
| DEFLATE | [RFC 1951, version 1.3](https://www.rfc-editor.org/rfc/rfc1951.html) |
| gzip | [RFC 1952, version 4.3](https://www.rfc-editor.org/rfc/rfc1952.html) |

Comments distinguish format rules from internal properties, such as ownership,
buffer capacity, and call scheduling. A related RFC section gives context for
an internal property. It does not make that property an RFC requirement.
Format-neutral ownership and allocator specifications explicitly state that
the RFCs have no corresponding requirement.

An RFC reference is not a claim of full section coverage or successful
verification. Fixtures, restricted models, and experiments retain their stated
limits. The imports in `verus/lib.rs` define the default verification scope.

## Model notes and historical results

The internal `encoder_symbols.rs` model describes SymBuf's three-byte records
(little-endian distance plus literal/length byte), not emitted RFC bytes.
An independent roundtrip theorem fixes that layout. Actual reset/literal
producers refine it; paired corruption of layout, code and immediate frame is
rejected by the unchanged theorem. `symbol_tally::literal` additionally composes
actual storage and frequency updates: mass equals record count plus the EOB
seed, headroom follows from capacity, and the flush decision preserves a spare
record slot. These contracts use the existing frequency/selection/padding
models as well as `encoder_symbols`. This tranche now qualifies1470/0 with226
bindings and318 inputs. Raw ownership, match writes, iterator correspondence,
the complete histogram ledger and State induction remain open.

`encoder_length_encoded_cost.rs` gives final-length frequency-weighted bit cost
under RFC1951 section3.2.5, using `encoder_length_cost::extra` for extra-bit
table interpretation. Its tree still holds frequencies, before canonical
assignment overwrites that union field with codes. The audit dependency includes
`encoder_length_cost`, `encoder_heap_lengths`, `encoder_length_reassign`,
`encoder_heap_initial`, `encoder_heap_inventory` and `encoder_tree_weight`.
Normalization, archive mass and upper/lower bounds now compose into actual
constructors (live focus23/0), now qualified1482/0. This does not independently prove
the stored frequencies equal the complete input-token histogram.

`encoder_fixed.rs` interprets encoder fixed literal/length entries using the
existing RFC1951 sections3.1.1/3.2.6 `fixed_trees` code/length model and bit
reversal. Its semantic dependencies also include `bits` and `encoder_code`
for the independent stored-bit/MSB-first wire correspondence. Actual fixed
constant constructors refine these entries and the existing five-bit distance
model, preserving the original288/30 cells. Their minimum-length and dummy-debit
contracts additionally depend on `encoder_length_encoded_cost` and
`encoder_heap_padding`. Combined focused verification passes27/0; twelve focused
controls pass, including joint constructor/contract/model corruption rejected
by the unchanged wire theorem. Fresh unrestricted acceptance qualifies1509/0
with12 full controls,325 source identities,3900 case hashes and194 unchanged
independent proof hashes reconciled. Full emitted-stream correspondence
and independent human interpretation review remain separate obligations.

The actual `tree_extra` constants reuse `huffman::{length_extra,distance_extra}`
and `dynamic_header::{repeat_extra_width,wire_symbol}` rather than introducing
another interpretation of RFC1951 sections3.2.5/3.2.7. Their consumer
`tree_header::finish` obtains wire order from a checked execution-mode
initializer and proves the omitted-zero suffix and exact14-bit count overhead
plus three bits per retained rank. Joint focus7/0 and nine controls pass.
The original helper rank2 fallback is modeled, not reclassified as RFC-valid:
the constructed-tree minimum rank and enclosing State budgets remain open.

The subsequent constructor contracts preserve each positive-frequency input
symbol as a nonzero code, with the configured maximum length and returned
symbol bound. The `encoder_tree_runs::positive_literal` induction follows the
existing decoder-backed expansion semantics: any positive output length
requires a literal symbol1..15 somewhere in the token sequence. Actual scans
carry that fact into BL frequencies, and the header selector maps a surviving
BL code to its retained wire rank using `dynamic_header::wire_inverse`.
No new canonical model or runtime representation is introduced. Focused
constructor/scanner/header scopes and their mutation controls pass. Full
qualification reaches1518/0 with254 bindings; nine controls and327-input
provenance reconcile. The actual sequential State caller remains open.

The next join imports actual fixed encoder constants and static descriptors.
Initializer contracts reuse the existing `encoder_fixed`, `fixed_trees`,
`huffman` and `dynamic_header` interpretations. They bind exact table contents,
extra-bit widths, bases, alphabet sizes, maximum lengths and fixed-cost facts
to the native descriptors. The seven tree parameters are shared source too.
Focused verification and full qualification pass:1535/0,271 bindings,10 controls
and330-input provenance reconciled. Sequential State composition remains open.

`encoder_tree::self_assigned` now transfers canonical bit/code properties from
the assignment input's lengths to the final tree's identical lengths. The actual
raw and descriptor-level constructors export this property with a valid complete
histogram, rather than asking their consumer to supply a successful intermediate
tree. Initialization factories and descriptor construction pass focused proofs.
The native generic constant alias and derived Clone specifications remain
unproved tool boundaries; they are not hidden by these output properties.
Full qualification reaches1542/0 with275 bindings, eight controls and332-input
provenance reconciled on the corrected warning-classifier source.

The native-used sequential constructor now consumes raw frequencies and the
existing static descriptor facts. `encoder_tree_sequence` supplies selection/
mass and prefix-frame lemmas, not a second executable or a new RFC model.
The actual L/D/BL calls derive funding and scanner bounds; final canonical
prefixes/complete histograms and non-fallback header selection follow from the
accepted component contracts. Focus12/0 and fresh qualification1546/0 with276
bindings pass; eight controls and335-input provenance reconcile.
State/SymBuf production of the
raw entry conditions and exact complete emitted-stream accounting remain open.

`encoder_symbols::literal_occurrences` interprets the literal subset of SymBuf
records: distance zero identifies a literal, while a nonzero distance identifies
a match whose stored byte is not a literal occurrence. `literal_histogram`
relates these counts to slots0..255 and the EOB seed; it deliberately does not
claim the remaining length/distance histogram. The generic append lemma and
independent mixed-record fixture connect the model to actual initialized
storage and literal tally. Per-byte discrepancy conservation avoids requiring
an already-correct history at tally entry. Focus13/0 and separate recursive-spec
termination1/0 pass. Full qualification reaches1550/0 with277 bindings,15 controls,
335-input provenance and196 unchanged paired proof hashes reconciled.
Raw match-store/State induction remain pending.

`encoder_match` interprets native length offsets and distance-table groups using
the existing RFC1951 `huffman` base/extra-bit definitions. `length_cell` additionally
requires the dedicated code285 for length258. `distance_cell` represents low
distances directly, high distances by both endpoints of128-value groups, and
the two unused native holes as zero. The actual table constants, factories and
lookup helpers consume these properties. `encoder_match` proof helpers supply
checked capacity values and independent endpoint fixtures; none execute a second
encoder. Focus25/0 and thirteen semantic controls pass, including paired
code/model rejections by unchanged endpoint contracts. Full qualification
reaches1568/0 with290 bindings,13 controls and340-input provenance reconciled.
Six additional uniqueness/successor/order lemmas establish disjoint RFC
intervals and connect the actual match-frequency updates to the selected
symbols. Fresh combined focus35/0 and12 semantic controls pass. Full
qualification reaches1575/0 with291 bindings;340 identities,4080 case hashes
and396 unchanged paired proof hashes reconcile. Exact length/distance token
histories were the next producer join.

`encoder_symbols` now also counts RFC length/distance occurrences and defines
their histograms. Actual initialization exports empty histograms; literal
storage preserves length counts; match tally preserves all histograms under
logical record append. The independent fixed fixture distinguishes literal
length-like bytes, length257/258 and distance-code boundaries. Combined48/0
and8 focused controls pass. Full qualification reaches1579/0 with291 bindings:
340 identities,2720 case hashes and396 unchanged paired proof hashes reconcile.
Record validity, raw match-store append, owner/iterator and State proofs remain
open; the conditional histogram contracts do not establish those premises.

The native match completion suffix now consumes the post-store record-count
ledger to derive increment headroom, alphabet mass and distance-padding bounds,
then returns the exact reserved-slot flush condition. Focus18/0 and6 semantic
controls pass; full qualification reaches1580/0 with292 bindings,340 identities
and2040 case hashes reconciled. This does not verify the raw store or discharge
the enclosing State's ledger/ownership obligations.

The actual native iterator's three-byte decoder now refines `records` directly:
exact little-endian distance and unchanged literal/length byte. Focus12/0 and4
semantic controls pass; full qualification reaches1581/0 with293 bindings,
340 identities and1360 case hashes reconciled. Native comparison covers every
16-bit stored distance. This does not verify iterator traversal or ownership.

`encoder_match_words.rs` models RFC1951 section3.2.5 length/distance fields
using the supplied tree's selected Huffman prefix and exact low-first numeric
extra. It permits unused zero-length nodes; only selected nodes must be ready.
`match_parts`/`match_fields` preserve length-before-distance order with clean
unused bits and total width at most48. Independent fixed-prefix fixtures and
the generic length-prefix-first theorem reject prefix erasure or coordinated
runtime/model reversal. Actual const builders and dynamic concatenation now
qualify1595/0 with298 bindings and23 full controls. All343 identities,
7889 case hashes and600 unchanged independent proof hashes across6 pairs
reconcile. This does not prove supplied-tree canonicality, actual token/history
correspondence, static precomputation or physical bitwriter emission.

`fixed_match_fields` instantiates the same match semantics with the independent
RFC fixed literal and distance models. Actual fixed precomputation now supplies
each length field, including checked narrowing, while actual fixed-table
contracts establish selected-node readiness. The optimized native concatenation
refines that specialization, now qualified1604/0 with301 bindings and13 full
controls. All343 identities,4459 case hashes and200 unchanged proof hashes
across2 paired controls reconcile. This closes the actual precomputation binding,
not the physical output, dynamic token-history/constructor or State joins.

The constructor/history readiness join now qualifies1607/0 with301 bindings.
Canonical assignment implies selected-node cleanliness; actual sequential tree
construction preserves this guarantee for positive original frequencies.
Logical match occurrence induction and exact histograms supply those positive
frequencies. Ten full controls and the343-input audit qualify this conditional
bridge, not the correspondence between raw records and logical token history.

## Qualified Pending and encoder codeword foundations

`initialized_contents` additionally relates a borrowed `MaybeUninit<u8>`
sequence to exact initialized logical bytes. Independent byte-projection and
append lemmas connect the actual typed writer's footprint to that view.
The physical writer/append tranche qualifies1612/0 with303 bindings and11
full controls. Standard-library initialization contracts remain in the pinned
official TCB; raw ownership and slice materialization are not proved here.
Subsequent lifecycle/view and combined metadata-write composition qualifies
1615/0 with304 bindings and12 full controls. Initialized prefix/suffix views
survive actual reset/drain/rewind; direct producer guarantees ensure the model
admits both empty and nonempty output. Physical bit-writer and ownership joins
remain open.

`pending.rs` models bounded, canonical-empty metadata and logical byte
segments. Independent lemmas establish consumed suffixes, retained prefixes,
and append contents/frame under a specified byte replacement. Actual
metadata helpers call these lemmas. `encoder_code.rs` separately models
MSB-first Huffman wire order, with an independent numeric interpretation.

The actual flush/alignment composition additionally links `initialized_contents`
to RFC low-first `input_bits`, preserving the unflushed suffix or emitting only
zero padding. The focused producer/dependency scope passes30/0; fresh
qualification reaches1617/0 with306 bindings and13 full controls. It does not
discharge raw ownership or incoming State/capacity premises.

Physical overflow emission subsequently composes the prepared eight bytes with
the retained field suffix in a21/0 focused scope. Fresh qualification reaches
1618/0 with307 bindings and9 full controls;344 source identities,3096 case
hashes and200 unchanged independent proof hashes across2 paired controls
reconcile.

`encoder_length_encoded_cost::static_maximum` includes fixed prefix and extra
bits. The weighted upper-bound proof compares it against the existing
`encoder_length_cost::fixed` interpretation, including empty static tables.
Actual13/18 descriptor bounds and dummy accounting compose through sequential
construction; the independent match-word model also bounds actual fixed words
by31 bits. The integrated scope passes50/0; fresh qualification reaches1623/0
with307 bindings,11 controls and344-source provenance reconciled.
These cost and field bounds do not close
record-slot, block-choice, Pending-state or ownership joins.

`encoder_block_cost.rs` models three-bit-header octet rounding and the
constructor-derived record budget. Its independent rounding theorem requires
exactly enough whole bytes with at most seven padding bits, rejecting shared
code/model under-rounding. Capacity arithmetic covers the fixed budget and a
stored alternative under the actual size/window guard and at most64 incoming
bits. Actual rounding/choice helpers and the sequential budget producer pass
live10/0; fresh qualification reaches1631/0 with310 bindings,11 controls and
348-source provenance reconciled. These are
numerical contracts, not a proof of valid stored LEN fields or physical emission.

The actual typed match-record append now discharges the existing independent
three-byte record/frame model through the pinned `copy_from_slice` contract.
Live focus passes13/0, nine focused controls and native/reference/quality gates
pass; fresh qualification reaches1633/0 with311 bindings,9 full controls and
348-source provenance reconciled. This connects actual distance/length
storage, not raw allocation ownership or the full State/history theorem.
The subsequent actual composed match event preserves physical records,
counter saturation, all histograms and the reserved-slot/frequency ledger.
Literal events preserve untouched distance histograms as well. Live28/0 and
12 focused controls pass; fresh qualification reaches1635/0 with313 bindings,
14 full controls and348-source provenance reconciled, with
native/reference/quality gates passed. Entry-invariant and raw-owner producers
remain separate.

`encoder_length_encoded_cost::fixed_prefix` exposes exact fixed cost as a direct
symbol-indexed frequency/width sum. Selected-leaf induction and archive
permutation forward this equality through actual finishing and raw construction,
with the dummy debit retained. Live19/0, ten focused controls and native/quality
gates pass; fresh qualification reaches1638/0 with313 bindings,12 controls and
348-source provenance reconciled.
The subsequent frequency-perturbation/trailing-zero/dummy-cancellation proofs
connect the exact original unpadded histogram cost through actual raw,
descriptor and sequential construction. Actual L/D constants supply the
zero-extra-bit condition; generic entry domains are unchanged. Live36/0,
nine focused controls and native/quality gates pass. Fresh8710/54af qualifies
1642/0 with313 bindings,11 controls and348-source provenance reconciled.
Record-word and emitted-bit equality remain open.

An isolated deterministic fixed-word-size model and its RFC interval-coverage
proofs pass34/0 with actual packing. Length258 uses its distinct symbol285;
existing uniqueness identifies all valid chosen codes. Eleven focused controls
pass, as do promoted live34/0 and native/quality gates. Fresh1647/0 and11 semantic
controls pass, but the strict audit rejects paired proof-file mutations; this
run is not qualified. Corrected pairs leave every proof untouched, and the
audit is unchanged. This continuation is outside1642 and does not
yet equate the histogram sum with the complete record-word sum.

The independent record-sum continuation passes20/0: predecessor histograms and
frequency perturbation prove exact record costs plus EOB7, and actual descriptors
and sequential construction export the conditional equality. Ten focused
controls pass. Promoted live54/0 and six native constructor regressions in both
configurations pass, with quality gates. Corrected paired focus passes54/0
and51/3 without modifying proofs; fresh combined21-control qualification is
complete. Full State history, iterator and
physical byte/capacity correspondence remain separate.
Fresh acceptance is1651/0 with313 bindings;21 controls and the final source
audit pass, reconciling348 identities,7308 case hashes and202 independent proof
hashes. The subsequent history-budget snapshot below supersedes this one.

An isolated continuation passes25/0 for bidirectional append validity, actual
initialization/storage/tally validity preservation and normative record-size
bounds. The sequential constructor conditionally exports8*n+7..31*n+7.
Ten focused controls pass2 equivalents25/0 and8 incorrect24/1. Promoted live25/0,
nine storage and six constructor tests in both configurations, and quality
gates pass. Fresh49a6/29fa qualifies1654/0 with313 bindings:12 controls,
348 live/frozen identities,4176 case hashes and202 unchanged independent proof
hashes reconcile. The iterator snapshot below supersedes this one. Raw storage entry domains
are unchanged and full State/physical output obligations remain open.

Compiler probes confirm unsupported `chunks_exact` and demonstrate3/0 for a
custom record iterator's `next`, `size_hint` and `count` against official vstd
iterator laws without local assumptions. This is unregistered capability
evidence only; the production iterator and raw ownership are unchanged.

The subsequent isolated production iterator passes10/0, using the existing
record model/decoder and official vstd iterator laws. Its byte storage remains
private; exact size/count, tails and exhaustion pass ten native adapter tests
in debug and optimized builds. Four new bindings are now promoted; ten
focused controls pass2 equivalents10/0 and8 semantic rejections before promotion.
Live10/0, ten storage tests in both configurations, three reference-compression
tests and lint/formats pass. Fresh688c/4fa8 qualifies1658/0 with317 bindings:
12 controls,348 live/frozen identities,4176 case hashes and202 unchanged
independent proof hashes reconcile. The physical-send snapshot below supersedes it.
Raw ownership and whole State emission remain unproved.

An isolated physical-send composition initially passes2/0, connecting actual
prepare/overflow-write operations to initialized output and exact emitted/cache
bit concatenation. Two helper regressions pass debug/optimized; ten focused
controls pass2 equivalents2/0 and8 semantic rejections1/1 after replacing an
undischarged bitwise-identity equivalent with an arithmetic identity.
Eight actual BitWriter/helper regressions and quality gates pass in the isolated
native snapshot. After the iterator audit, live2/0, eight BitWriter/helper
tests in both configurations, three reference-compression tests and quality
gates pass. Freshb211/b38d qualifies1659/0 with318 bindings/349 inputs:
12 controls,4188 case hashes and202 unchanged independent proof hashes reconcile
with the final live-source audit. The fixed-record snapshot below supersedes it;
typed-slice capacity premises do not establish raw Pending ownership.

The isolated unified fixed-record producer passes5/0, exporting exact normative
record width, clean unused bits and RFC literal/match fields. Six native
packing/emission tests pass in both configurations, with lint/formats.
Twelve focused controls pass3 equivalents5/0 and9 incorrect4/1, including two
inherited width controls whose anchors were narrowed without changing their
mutations. Promotion passes live5/0, six packing/emission tests in both
configurations, three reference-compression tests and quality gates.
Fresh54a7/4f72 qualifies1660/0 with319 bindings/349 inputs:14 controls,
4886 case hashes and202 unchanged independent proof hashes reconcile with
live source. This is the preceding qualified snapshot.
The actual fixed-loop adapter preserves trace/debug order; raw State and loop
induction are still outside this result.

The isolated record-cursor cost continuation passes26/0 for concatenation,
additive sums, head removal and actual `next` cost consumption/exhaustion.
Closed validity/cost views keep the record model private. No entry domain or
executable behavior changes; ten native storage/iterator tests in both
configurations and quality gates pass. Ten focused controls pass2
equivalents26/0,4 incorrect25/1 and4 incorrect24/2. Promotion passes live26/0
and native/quality gates. Fresh acceptancebb1f passes1663/0 with319 bindings/
349 inputs. Twelve controls3394 pass3 equivalents1663/0,4 incorrect1662/1,
4 incorrect1661/2 and1 paired incorrect1659/4. The completed audit reconciles
349 live identities,4188 case hashes and202 unchanged independent proof hashes.
At this milestone the qualified snapshot was1663. The isolated typed fixed-block loop
passes40/0 with dependencies for total-budget headroom, exact count/cache,
storage frame, initialized-output/prefix preservation and RFC record-field/EOB
bit-sequence induction. Thirteen focused controls and live/native/quality
promotion gates pass. Freshaa46/3ea4 qualifies1671/0 with320 bindings/
350 inputs:8 controls,2800 case hashes and404 unchanged independent proof
hashes across4 multi-edit controls reconcile with live source.
The dynamic-record producer passes23/0 under explicit supplied-tree readiness,
fourteen focused controls and promoted native/quality gates. Fresh31b8/3b0e
qualifies1673/0 with321 bindings/350 inputs:8 controls,2800 case hashes and202
unchanged independent proof hashes reconcile with live source.
The isolated dynamic-block loop passes43/0 for exact supplied-tree field/EOB
emission, initialized output/prefix, frame and total-budget headroom. Native
gates and twelve focused controls pass. Promotion passes live43/0 and native
gates. Freshe4fb/8f14 qualifies1679/0 with322 bindings/351 inputs: eight controls,
351 source identities,2808 case hashes and202 unchanged independent proof
hashes reconcile with live source.
Record distance bounds and serialized fields do not establish available LZ
history, original-input correspondence or dynamic header/codebook identity.
The isolated constructor-to-record-readiness join passes26/0 and native gates;
eight focused controls pass. Four exact files were promoted and live26/0 plus
native/quality gates pass. Freshdc9c/1a51 qualifies1681/0 with322 bindings/351
inputs: ten controls,3510 case hashes and202 unchanged independent proof hashes
reconcile with live source.
An isolated next join passes28/0 for exact supplied-codebook payload cost from
original histograms; native gates and nine focused controls pass.
The dependent57/0 candidate proves actual `optimal` covers payload and the
header prefix after dummy debits and scan framing. Native gates and twelve
focused controls pass. Eight exact files were promoted; live57/0 and native
gates pass. Fresh62d3/6c20 qualifies1686/0 with322 bindings/351 inputs: twelve
controls,4212 case hashes and202 unchanged independent proof hashes reconcile.
The isolated header-readiness13/0 candidate passes native gates/eight controls.
Its dependent27/0 schedule join exports nonvacuous readiness for all complete
literal/distance schedules using actual scan histograms and checked uniqueness.
Native gates and eleven focused controls pass.
The dependent28/0 candidate derives exact scheduled code-length cost from its
BL histogram and bounds it together with payload/header-prefix costs by actual
constructor `optimal`. Native gates and eleven focused controls pass.
Eight files were promoted; live28/0/native gates pass. Fresh51b9 acceptance
passes1691/0 with322 bindings; fourteen full controls and351-input live audit
pass at73d9, with4914 case hashes and202 unchanged independent proof hashes
reconciled. This qualifies1691.
The next isolated `header_words::fields` producer reuses `coded_token_ready`,
`coded_token_size`, independent repeat limits and numeric low-first extra-bit
interpretation. Focus13/0 and twelve controls pass, including joint producer/
width-model corruption with independent proofs unchanged. Its dependent actual
two-send emitter passes2/0 by composing initialized-prefix and bit-history
lemmas, preserving exact physical bytes/cache and storage frames. Native gates
pass; nine emission controls pass. Eight exact grouped files were promoted;
live14/0/native gates pass. Fresh2ac6/58e4 qualifies1693/0 with324 bindings,
353 inputs, fourteen controls,4942 case hashes and202 unchanged independent
proof hashes reconciled.
The next isolated actual run planner exports the exact existing `tokens(run)`
list. Joint17/0 and eleven controls pass; paired planner/model symbol corruption
is rejected by unchanged classifier/grouping semantics. The dependent physical
run loop reuses new `coded_tokens_bits`, concatenation and positive/bounded-cost
laws. Corrected module-level18/0, native gates and ten focused controls pass.
Ten exact files were promoted; live18/0/native gates pass. Fresh396d/735b
qualifies1699/0 with326 bindings/354 inputs: fourteen controls,4956 case hashes
and202 unchanged independent proof hashes reconcile. Next connect actual
cursor boundaries to the complete schedule and compose the physical run
contracts over the whole header-length sequence.
The next isolated whole-tree sender now passes8/0 and ten focused controls,
reusing `complete`, `unique_boundary`, `tokens` and `schedule_roundtrip` rather
than defining a second cursor or RFC expansion. The dependent actual count
producer reuses `dynamic_header::header_counts` and numeric low-first bit
interpretation;24/0 and native gates pass. Ten count controls pass,
including coupled encoder/model offset drift rejected by unchanged
decoder bounds and fixture proofs. Eight exact grouped files were promoted;
live32/0/native gates pass. Fresha9cc/8e28 qualifies1702/0 with328 bindings,
356 inputs, fourteen controls,4984 case hashes and202 unchanged independent
proof hashes reconciled.
`encoder_header_prefix.rs` now relates partial field sequences to the existing
`dynamic_header::{header_counts,length_header,wire_symbol}` interpretation.
The actual physical prefix sender reconstructs the counts and padded BL
length array with exact bytes/cache/frame accounting. Qualificationc08d/12ab
passes1710/0 with330 bindings/359 inputs, fourteen full controls,5026 case
hashes and204 unchanged independent proof hashes reconciled.
The subsequent `canonical_codes` predicate is only a conjunction of existing
canonical assignment and histogram/prefix-validity models. Zero-suffix
occurrence/start invariance and unused-leaf frames connect actual construction
to that premise; stored BL words then have the canonical numeric values of
the decoded prefix lengths. Combined59/0, ten focused controls and native
gates pass. Twelve files are promoted and qualificationc98d/f6ff passes1715/0
with330 bindings/359 inputs: ten full controls,3590 case hashes and204
unchanged independent proof hashes reconcile. The next isolated
`canonical_tokens_bits` model reuses existing canonical/MSB-first code and
repeat-extra semantics, not stored codewords. An induction connects those bits
and their cost to the actual scheduled tree sender; the expanded scope with
exact count/prefix witnesses passes22/0. The actual complete physical header
composer now exports canonical bits, separate-tree expansion, cumulative
header capacity and frames; constructor readiness is derived rather than
assumed. Combined focus passes25/0 and native/quality gates pass. New mutation
controls pass;14 files are promoted and acceptance reports1718/0.
Fresh862f/e5f0 qualifies1718/0 with15 controls,5415 case hashes and204 unchanged
independent proof hashes reconciled. The next physical header/payload
composition and constructor budget pass13/0 with ten focused controls and
native gates;11 files are promoted and live gates pass. Its qualification is
complete at0997/8d9c:1720/0,332 bindings/363 inputs, ten full controls,3630
case hashes and204 unchanged independent proof hashes. The next isolated
canonical payload field relation and constructor-produced symbol domains
pass9/0, ten focused controls and native gates. Seven files are promoted;
live gates pass and freshb1d5/8d60 qualifies1726/0 with ten full controls,
3650 case hashes and206 unchanged proof hashes. The subsequent decoder-prefix
bridge passes13/0 and ten focused controls; three proof/model/control files
are promoted and live focus/formats pass. Fresh3dfb/1faa qualifies1730/0 with
ten full controls,3650 case hashes and206 unchanged independent proof hashes.
The next physical dynamic-frame composer passes14/0 and ten focused controls;
seven files are promoted and live native/quality gates pass.
Freshfec8/9b65 qualifies1731/0 with ten full controls,3660 case hashes and206
unchanged independent proof hashes.
The next cost-selection guarantee bounds framed and aligned bytes under
constructor-cost and record-budget premises; live24/0,13 focused controls
and native gates pass. Fresh8062/882c qualifies1733/0 with13 full controls,
4758 case hashes and206 unchanged independent proof hashes.
The isolated complete alignment-history relation passes39/0, ten focused
controls and native gates. Four files are promoted; live39/0 and native gates
pass. Fresh5c73/6f0c qualifies1734/0 with ten full controls,3660 case hashes and206
unchanged independent proof hashes. The next scalar prefix-search relation and
independent maximality proof pass3/0 with eight focused controls and native
gates; it is included in the joint promotion below.
The isolated fixed-frame composer passes13/0, combined45/0 and native gates;
ten controls pass. Scalar prefix and fixed framing are grouped for one
guarded promotion/qualification: eleven files are promoted, live45/0 and
native gates pass. Freshba7a/8c42 qualifies1738/0 with18 full controls,
6678 case hashes and416 unchanged independent proof hashes.
The next isolated scalar-input window relation and overlap induction pass10/0
with decoder-copy dependencies, twelve focused controls and native gates.
The actual scalar function exports conditional input-prefix reproduction;
real State/window correspondence is still a caller obligation.
The next exact zero-byte-prefix theorem and shared runtime helper pass9/0,
coupled29/0 and native gates; all twenty word/history controls pass.
Seven guarded files are promoted, with live29/0 and native gates passing;
grouped unrestricted qualification passes1744/0 with336 bindings/372 inputs,
20 full controls,7440 case hashes and416 unchanged independent proof hashes.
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
passes86/0: its exact minimum-run criterion follows from the existing
longest-prefix model, not a new scan oracle. Explicit first-byte witness
instantiation repaired the initial85/1 proof failure. Eleven focused controls
and live/native gates pass; five guarded files are promoted. Qualification
passes1785/0 with352 bindings, eleven controls,379 source identities,4169 case
hashes and420 unchanged proof hashes across four paired controls.
The next actual discovery/tally/consumption step reuses the same
window-input and token-prefix relations without introducing a second model.
It passes1/0 alone and87/0 with dependencies, including positive progress,
prior<3, histograms and exact flush status. Native gates and thirteen focused
controls pass; six guarded files are promoted. Live87/0 and native gates pass.
Unrestricted step qualification runs.
Qualification passes1786/0 with353 bindings, thirteen controls,379 source
identities,4927 case hashes and630 unchanged proof hashes across six paired
controls. The next actual batching loop uses the same prefix
and window relations for induction, passing6/0 and combined89/0. Entry-state
snapshot equalities are explicit loop invariants. No second decoder or
token-history model is introduced. Thirteen focused controls pass; six guarded
files are promoted. Live89/0 and native gates pass; unrestricted batch
qualification runs. Whole State/window producers remain open.
Batch qualification passes1788/0 with354 bindings, thirteen controls,
379 source identities,4927 case hashes and630 unchanged proof hashes across
six paired controls. The next isolated `payload_history` grammar reuses decoder
source-prefix/extra-bit meanings and the RFC overlapping-copy recurrence.
Record/sequence/EOB induction connects it to token history and the actual
dynamic emitter's physical bit witness. Combined25/0 passes after a checked
copy-output bridge isolates copy normalization and opaque history predicates
avoid recursive unfolding. Targeted equivalent and incorrect distance/length
controls pass without budget changes. All thirteen focused controls pass;
six files are promoted against qualified1788. Live25/0 and native gates pass;
payload-history qualification passes1798/0 with354 bindings, thirteen controls
and381 source identities. The dynamic framed caller qualifies1798/0 with fourteen
controls,5334 case hashes and212 unchanged paired proof hashes. The fixed-code
history bridge and actual fixed block/frame emitters pass35/0, native gates and
all fifteen focused controls. Six guarded files are promoted; live35/0 and native
gates pass. Fixed-history qualification passes1804/0 with354 bindings, fifteen
controls and382 source identities;5730 case hashes and214 unchanged independent
proof hashes across two paired cases reconcile. This establishes a decoding
path, not complete native decoder progress/accounting or independent model review.
The next Huffman-only single-step and batching loop preserve original
input history and exact cursor/storage ledgers. Combined focus19/0 and native
gates pass; all seventeen focused controls pass. Eight guarded files are promoted;
live19/0 and fresh13-test native runs in each mode pass. Unrestricted qualification
runs with384 inputs and356 bindings. The first1807/0 acceptance stopped on a
paired XOR-zero equivalent in the payload-history proof, repaired by an explicit
checked scalar identity. Fresh14/0 focus and equivalent14/0 versus incorrect12/2
paired controls pass. Fresh unrestricted qualification passes1808/0 with356
bindings, seventeen controls and384 identities;6528 case hashes and642 unchanged
independent proof hashes across six paired cases reconcile. This is the latest
qualified snapshot.
The isolated stored-block model separates LEN/NLEN byte arithmetic and exact
body bytes from an independent decoder length interpretation. Actual word/body
production and complete32-bit length acceptance pass9/0; the physical stored
frame/header/alignment join passes combined11/0 and all22 focused controls.
The actual alignment/refill/peek/parser caller and independent body-bitstream
interpretation pass combined16/0 and all11 reader controls. A successor actual
bounded payload transfer passes combined20/0 with native/reference/Clippy gates;
all ten focused controls pass. Its typed-byte copy proves exact initialized output,
untouched storage, all three budgets and remaining-length progress, without
assuming a raw input reinterpretation. The final reader contract proves successful
count32 and no surplus under the explicit entry-count32 bound. Twenty-three guarded
files are promoted; live20/0, native/reference and mixed-block public streaming
gates pass. Unrestricted acceptance passes1828/0 with364 bindings and395 inputs.
The first45-control run stops on an expected-diagnostic mismatch: the stronger
count32 assertion now rejects the wrong refill width before the old precondition
diagnostic. Only the exact expected assertion is corrected after guarding all
live source identities. Fresh qualification passes1828/0 with364 bindings
and395 inputs:45 controls give11 equivalents1828/0,33 incorrect1827/1 and one
incorrect1824/4;395 identities,17775 case hashes and218 unchanged independent
proof hashes across two pairs reconcile. Genuine stored-stream-repaired records
are retained. Raw State/BitReader/Writer ownership, the caller's
cache/reset invariant, copy performance and complete stored-stream induction
are not established by this boundary.
The next independent block-start model interprets BFINAL and all four BTYPEs
directly from RFC bit positions and is joined to actual emitted encoder tags.
The actual reader/bridge/stored scope passes25/0 and all12 focused controls,
including unchanged independent-proof rejection of paired native/model
corruption. A successor's actual scalar payload/dynamic-header return-bound
induction passes joint111/0 plus a function-focused Huffman caller scope4/0.
Bulk alphabet fields may load64 transient bits; the real draining loop proves
a final count bounded by its entry count or7, not a false intermediate32 bound.
Other new reader/caller contracts use the entry count or22. Native60 tests per
mode, six public tests,20 references and quality gates pass. An off-by-one
negative is not accepted after reaching the unchanged solver limit. Eleven
controls with simpler false no-growth mutations and unchanged proofs pass:
four equivalents111/0 and seven incorrect110/1.
The next actual public-priming guard/reset/append producer passes1/0 and
joint112/0, with exact signed low-first bits, zero/error frames, negative
clearing and conditional count32/clean-cache preservation. The general
callback primitive is retained separately. Native62 tests per mode, three
public sync/priming tests,21 references and quality gates pass. All nine new
function-focused controls pass (two equivalents1/0, seven incorrect0/1), and
both reanchored existing fill controls pass2/0 versus0/2.
These focused phases were isolated; the later combined promotion below includes
them. Actual State/window producers remain open.
The next isolated `zlib_header` model preserves full raw cached-word FCHECK
compatibility, legacy error order/window updates and exact zero/four-bit
consumption. An independent RFC1950 theorem instead classifies every exactly
two-octet CMF/FLG word, with FCHECK31, CM8, CINFO/window and FDICT correspondence.
The actual parser and independent bridge pass6/0; the real `Mode::Head` calls
the parser through BitReader without changing subsequent dispatch/reset.
Joint decoder/header/cache/priming scope passes118/0; four Huffman reader checks
pass separately under function filtering. Native64 tests per mode, twelve public
tests,21 references, Clippy and formats pass. All eight wrapped-empty fixtures
also decode independently with standard zlib and exact trailing input.
Fourteen controls pass three equivalents6/0 and eleven incorrect5/1, including
unchanged independent-proof rejection of paired FDICT/native-model corruption.
All402 identities,5628 case hashes and222 independent proof hashes across two
pairs reconcile. Thirty exact files are guarded against qualified1828 and
promoted. Live118/0 plus four Huffman checks, native64 per mode, public12,
references21 and quality gates pass. Fresh unrestricted acceptance passes1840/0
with367 bindings and402 inputs. The48-control attempt fails on an algebraically
equivalent fill contract because a downstream NeedInput witness does not close.
A ghost-only explicit consumed-bit/concrete-word witness repair passes44/0;
equivalent44/0 and false41/3 controls reconcile402 identities and804 case hashes.
Its one-file promotion guards all402 live identities. Exact unrestricted replay
runs before fresh qualification; latest fully qualified remains1828.
The next isolated gzip model preserves full raw-word magic equality and raw
i32 flag storage on success/error. Actual marker/method/reserved-flag producers
and an independent all-ID1/ID2/CM/FLG RFC1952 theorem pass4/0; joint scope122/0.
Native65 tests per mode, fourteen public tests,58 references, Clippy and formats
pass. The new gzip regressions cover318 valid optional-flag/FHCRC schedules and
48 error schedules; seven fixtures also decode independently with standard zlib.
Fifteen controls pass three equivalents4/0 and twelve incorrect3/1;406 identities,
6090 case hashes and336 unchanged independent proof hashes across three pairs
reconcile. Both paired corruptions fail in the unchanged independent RFC proof.
This source is unpromoted.
Header-prefix provenance, following reset losslessness, optional-field/checksum
induction, dictionaries and raw State/FFI ownership remain separate joins.

The isolated wrapper-word model decodes four low-first cached octets as a
network-order value. Actual const byte operations and an independent RFC1950
octet theorem pass3/0; joint scope125/0. Unsupported standard conversions are
not replaced with assumptions. Native66 per mode, fifteen registered public
tests,63 references and quality gates pass. Eleven controls pass three
equivalents3/0 and eight incorrect2/1;409 identities,4499 case hashes and226
unchanged independent proof hashes across two pairs reconcile. Coupled
native/model outer-octet corruption fails in the independent theorem.

The next actual header-state producer joins parse results to distance limit,
zlib-family/checksum initialization and reset, preserving exact error metadata.
Its8/0 and joint127/0, native67 per mode, public15, references63 and quality gates
pass. Twelve controls pass three equivalents8/0 and nine incorrect7/1;
409 identities and4908 case hashes reconcile. The conditional payload frame requires
exactly16 counted bits. Exact two-octet provenance, the supplied checksum seed's
constant binding and enclosing ownership remain open. Both successors remain
unpromoted.
The next actual dictionary-ID reader joins the four-octet numeric interpretation
to checksum assignment and cache reset. A general counted-prefix theorem passes
function focus1/0; header/word scope13/0 and joint129/0 pass. Native68 per mode,
public15, references63 and quality gates pass. Twelve controls pass three
equivalents5/0 and nine incorrect4/1;409 identities and4908 case hashes reconcile.
Following-payload preservation requires exactly32 counted bits. Exact wire
provenance, dictionary validation and enclosing ownership remain open.
The next checksum-word model selects RFC1950 network order for the zero zlib
family tag and RFC1952 low-first order for every nonzero signed gzip tag.
Actual selection and independent octet theorems pass8/0; native69 per mode,
public16, references63 and quality gates pass, including212 nonzero-CRC streaming
schedules. Controls, actual checksum correspondence and whole State remain open.
State free-capacity and ownership remain open.
State free-capacity, match-discovery and stream joins remain open.
Raw ownership and complete State/stream obligations remain open.

Actual reversal and canonical first-code recurrence join these foundations.
This does not prove that the raw Pending storage performs the modeled
replacement or owns initialized bytes. Fresh05e4/d28d qualifies1165/0 with184
bindings:18 controls pass5 equivalent1165/0,12 incorrect1164/1 and1 model1163/2.
All209 source identities/3762 case hashes reconcile;2 paired controls preserve
122 independent proof hashes. Three genuine records are retained.

The subsequent `encoder_tree.rs` model specifies per-symbol wire order,
cleanliness and unchanged lengths/unused entries/tail. A separate frame
induction supports the actual assignment loop; `assigned_symbol_value`
independently recovers each canonical number. Integrated focus passes19/0.
Fresh2216/5d39 qualifies1171/0 with185 bindings:9 controls pass2 equivalent
1171/0,6 incorrect1170/1 and1 model1169/2. All214 identities/1926 case hashes
and124 unchanged proof hashes across2 pairs reconcile;3 records are retained.
Histogram, complete-code-space and RFC alphabet premises still need actual
tree-producer proofs; debug logging and raw ownership remain separate boundaries.

The subsequent `encoder_heap.rs` model specifies the active-symbol list and
maximum. Independent membership uses direct nonzero-frequency semantics,
separate from the model's activity predicate. Actual initialization and these
lemmas pass focused7/0. `encoder_heap_order.rs` additionally models primary
frequency/secondary depth ordering; independent lemmas establish root minimum
and preservation through promotion, final restoration and node movement.
Actual initialization/sifting pass combined22/0, with exact active-node
multiset and frame. The222-input/188-binding continuation qualifies35d7/e146
at1192/0:21 controls pass4 equivalent1192/0,15 incorrect1191/1 and2 incorrect1190/2.
All222 identities/4662 case hashes and256 unchanged proof hashes across4 pairs
reconcile; three genuine records are retained. Whole forest construction,
frequency/depth conservation, length balancing and caller ownership remain open.

The subsequent `encoder_heap_mass.rs` model adds positive-weight forests,
conserved mass and Fibonacci depth bounds. Separate lemmas preserve these
under two-minimum merging and permutations; an independent strict-growth
theorem requires each parent depth to exceed both children. Actual removal
and parent writes are integrated and pass dependency focus39/0 before the
strict-growth addition. Fifteen focused controls pass3 equivalent18/0,
11 incorrect17/1 and1 model16/2, including rejection of a joint depth-model/
native no-growth mutation by the unchanged independent theorem.
Fresh06fc/e080 qualifies1210/0 with190 bindings:15 full-kernel controls pass3
equivalent1210/0,11 incorrect1209/1 and1 model1208/2. All228 identities/3420
case hashes/132 unchanged proof hashes across2 pairs reconcile; three genuine
records are retained. These are conditional foundations, not proofs that the
real constructor establishes the forest premises. The later
`encoder_heap_projection.rs` maps actual node indices to frequency/depth
records; exact record interpretation separates field semantics from the
recursive forest reasoning. Removal/permutation, unique/fresh indices,
parent writes and sift-readiness compose into the actual merge iteration.
The whole heap-collapse caller now additionally proves root mass, exact
count/archive position, bounded depth, termination and frames. Dependency
focus56/0 and native57 encoder tests pass. Qualification1db0/f051 passes1226/0
with192 bindings:19 controls pass3 equivalent1226/0,15 incorrect1225/1 and1
paired1224/2. All234 identities/4446 case hashes/136 unchanged proof hashes
across2 pairs reconcile; three genuine records are retained. Entry/forced-leaf
accounting, archived parent topology and actual length/histogram construction
remain separate gaps.

The constructor/archive/inventory scope passes20/0. The archive
model distinguishes active nodes from retired nodes, requires each retired
parent to appear earlier or remain active, and counts exactly two children per
created parent. Separate lemmas construct bounded paths from archived nodes to
the root. The executing constructor now preserves these invariants and exports
the finished topology and binary predicate. Independent witness lemmas expose
the actual two distinct child nodes, preventing a paired zero-count model from
passing. Exact inventory connects those nodes to the original leaves and every
generated parent. All22 focused controls pass at1730; fresh acceptance293f is
1245/0 with193 bindings. Full controls/audit436f qualify this239-input scope:
4 equivalent1245/0,13 incorrect1244/1,3 incorrect1243/2 and2 incorrect1242/3.
All239 identities/5258 case hashes/140 unchanged proof hashes across2 pairs
reconcile; three genuine records are retained. Same-file paired edits are
reconstructed from frozen definitions before hash comparison. Unregistered preparation candidates
pass9/0 with exact positive-leaf permutation, forest and mass derivation.
Unregistered length candidates pass11/0: original parent pointers define root
distance, and a processed-prefix invariant explains their in-place replacement
by clamped lengths. Actual root initialization and single-node assignment
consume those premises; the whole `gen_bitlen` producer is not yet proved.
Exact padding-cost candidates pass2/0. Histogram-weight/actual balancing
candidates pass20/0 and connect to the existing RFC prefix-slot recurrence,
but their enclosing caller remains open. Tree-weight/histogram/increment
candidates pass35/0: finite parent partitioning and binary child counts derive
the exact twice-excess overflow relation and shorter-prefix bound, and an exact
leaf histogram transfers those facts to buckets. Histogram cardinality,
zero-unused-bucket semantics and advancement through the actual increment are
proved separately. Skipping internal archived nodes is connected to the exact
original-leaf inventory. The whole19-module candidate focus passes77/0, and two
native integration tests pass debug/optimized. Producing that histogram in the real first-pass caller,
costs and final length reassignment remain open.
Six focused histogram controls pass at3c42 with246 frozen inputs per case.
The next entry/cost/first-pass candidates close local histogram production and
exact cost accumulation under explicit caller bounds, including an independently
checked interpretation of actual extra-bit table entries. Archive uniqueness
derives the increment capacity. All24 candidate modules pass combined86/0.
Real State entry premises, balanced-histogram composition, final reassignment
and native caller integration remain separate obligations.
The actual first-pass/balancing helpers are now native-called by `gen_bitlen`.
Their live dependency focus passes75/0, with63 native encoder tests and lint.
All20 integrated focused controls pass on the258-input scope, and fresh dd1c
acceptance qualifies1320/0 with199 bindings after all20 full controls/audit7fd0:
6 equivalent1320/0,11 incorrect1319/1,1 incorrect1318/2 and2 incorrect1317/3.
All258 identities/5160 case hashes/304 unchanged proof hashes across4 pairs
reconcile; three genuine records are retained.
Unregistered readiness/pipeline/reassignment/cost-readiness candidates pass30/0.
They derive complete prefix counts from the actual first pass, without assuming
its histogram or overflow/weight relation. `encoder_length_reassign.rs` defines
actual stored-length buckets, descending-histogram rank assignment, partial
histogram progress, exact length-frequency cost and untouched-node frames.
Its proofs connect reverse selection and native writes to the final histogram
and exact cost difference. Internal nodes contribute to neither leaf count
nor cost. Three pipeline/dispatch and seven scan/reassignment native tests
pass debug/optimized. The additional `encoder_length_cost_ready.rs` proof
compares generated cost with actual stored length-frequency cost and makes
the pipeline establish the subtraction lower bound. Changed-length `u16`
products and State counter addition headroom remain caller premises requiring
derivation.
The real `gen_bitlen` now calls the dispatcher and full reassignment loop.
Integrated dependency focus105/0,73 native encoder tests and all12 focused
controls pass. Fresh9b31/6c81 qualifies1350/0 with204 bindings on271 inputs.
All12 full controls pass3 equivalent1350/0,7 incorrect1349/1 and2 incorrect1347/3.
All271 identities/3252 case hashes/158 unchanged proof hashes across2 pairs
reconcile; three genuine records are retained.
The separate unregistered `encoder_length_assignment_ready.rs` continuation
passes9/0, relating actual archived buckets to symbol-indexed histograms,
preserving unused zero lengths and deriving active length bounds from exact
count equality. Its preparation frequency-frame dependency is now registered;
the candidate composes both first-pass and reassignment frames. The earlier
combined focus passed14/0. `encoder_heap_frequency_order.rs` models descending
archive order, the active/retired frequency frontier and sibling-pair frequency
sums. Nine lemmas derive their transitions and conditional original/clamped/
non-increasing length-frequency product bounds from removal/parent/frame and
sibling-position properties. The combined candidate focus passes26/0, including
local arithmetic checks; four frozen model controls pass. The frequency model
and eleven transition/product lemmas are now registered: the actual merge and
constructor initialize/preserve frequency state and export descending order,
exact sibling sums and root-distance products within their existing domains.
Focus16/0 and fresh86be/3727 qualify1364/0 with204 bindings. Six full controls
pass2 equivalent1364/0 and four semantic rejections;273 identities/1638 case
hashes reconcile. Three genuine records are retained. Canonical/preparation
candidates, State budgets and increasing-length products remain outside this
qualification; no whole-encoder claim follows.

`encoder_heap_initial.rs`, `encoder_heap_padding.rs` and
`encoder_heap_preparation.rs` now support the actual five-helper preparation
chain: symbol-frequency sums, exact forced-leaf costs/identities and complete
field frames feed the ordered initial forest. Fresh35a2/2bf0 qualifies1379/0
with209 bindings. Eight full controls and284-source provenance pass, including
an unchanged padding-step theorem rejecting a paired doubled debit.
Raw-tree composition and canonical readiness remain candidates. The registered
`encoder_length_strict_prefix.rs`, `encoder_length_balance_floor.rs`,
`encoder_length_product_bounds.rs` and `encoder_length_rank_product.rs` proofs
now connect actual overflow, preserved short buckets, Fibonacci ancestry and
rank/frequency order to every15-bit reassignment product. The integrated focus
passes52/0. Freshf71a/ee3c qualifies1401/0 with209 bindings; five full controls
and288-source provenance pass. The7-bit tree frequency limits, State budgets and actual canonical
caller remain separate.

The raw-frequency constructor composition now qualifies1406/0 with210 bindings
and291-source provenance. `encoder_heap_build_ready.rs` supplies prefix widening,
frequency frames and inventory permutation without a supplied prepared heap.
`encoder_length_assignment_ready.rs` is now registered and used by
`length_complete`: archive buckets become symbol-indexed histograms, preserving
unused lengths and establishing the actual canonical preconditions.
`encoder_length_completion_ready.rs` supplies generated-length, dynamic-headroom
and bounded-assignment bridges. `tree_finish` calls actual canonical assignment
and retains its length-tree/cost/frame witnesses. Their live focus passes72/0;
fresh326b/7804 qualifies1424/0 with212 bindings, seven full controls and295-source
provenance. The unregistered `encoder_tree_entry_ready.rs` continuation trims
the constructor inventory and preserves frequency-product bounds through
dummy insertion. With the new raw-tree caller it passes5/0 outside1424; actual
caller integration and public entry budgets remain open.

Raw-tree caller integration subsequently qualifies1429/0 with213 bindings,
five controls and297-source provenance. The next `encoder_scan_frequency.rs`
entry bound supports actual scan increments, paired-alphabet total mass316 and
safe7-bit products. `tree_frequencies` supplies zero initialization with exact
frames. Their live focus passes10/0; fresh a8bc/b1fe qualifies1439/0 with217
bindings, six full controls and301-source provenance. This is a bounded-frequency
producer theorem, not an exact run-length encoder model; State control-flow,
counter budgets and emitted-symbol correspondence remain separate obligations.
The integrated `encoder_tree_runs.rs` model reuses `dynamic_header` decoder
repeat semantics for literal/previous-length/zero groups. It adds token
expansion, histogram counts, input-length projection and a scan-result relation;
the shared native `Run` representation is part of this semantic audit surface.
Eight lemmas prove group expansion, concatenation/prefix framing and exact
two-scan composition. The actual scanner exports a token witness decoding to
the input with exactly its frequency increment. Combined focus23/0 and six
focused controls pass, followed by full1452/0 qualification with219 bindings,
ten controls and305-source provenance. Complete actual-emitter/bitstream
correspondence remains open.
The subsequent integrated `encoder_tree_cursor.rs` defines the encoder's
maximal-group policy and finite schedules, distinct from RFC token meaning.
The real scanner/emitter share a checked next-run helper; the scanner exports a
complete canonical schedule. Uniqueness/extension/roundtrip and caller proofs
pass32/0 jointly, outside1452. Sharing the helper does not itself verify the
entire emitter loop or Pending/bitstream composition.
Fresh f247/3a97 qualifies1461/0 with220 bindings, twelve full controls and309-source
provenance. The next `encoder_tally.rs` lemma and actual `tree_tally` producers
pass7/0 with reset/bound dependencies, deriving exact initial frequency mass and
the two-active-symbol/no-literal-dummy condition. They now execute in block
initialization and literal/length/distance tally paths. Actual SymBuf/token-ledger
induction and counter-budget joins are still required; this is outside1461.

## Qualified encoder field dispatch

Actual field-length dispatch derives append/merge preconditions and composes
the existing bit/byte models. No-emission gives the complete concatenation
and clean state; overflow gives exact first64 bits, total, and the original
pre-write partial metadata. It does not claim that a failed Pending write
rolls back the merge or leaves a clean register.
Fresh2501/da68 qualifies1144/0 with177 bindings; seven controls pass2 equivalent
1144/0 and5 semantic rejections1143/1, with197 identities/1379 case hashes
reconciled and3 genuine records retained. Canonical87/0,42 native encoder
tests in normal/debug-counter builds and lint/formats pass.
No full989-control/native191-test or performance replay. Pending ownership,
the complete enclosing method and public-input induction remain open.

## Qualified RFC block-header producer

`block_header_specs::bits` spells out RFC1951 3.2.3's named Stored/Static/Dynamic
BTYPE cases and BFINAL, rather than recasting the native enum. Its semantic
dependencies are the actual variant set and canonical `bit_specs` low-first
sequence/value definitions. `block_header_proofs::rfc_type_tag` independently
decodes the model to the specified tags/final flag; actual encoding also proves
zero unused bits. Requirement/model human review remains outstanding.

Fresh0192/6bd0 qualifies1143/0 with176 bindings. Eight controls pass2 equivalent
1143/0,4 code-only1142/1 and2 model/paired1141/2 rejections. The independent
tag theorem alone rejects paired reserved-tag corruption0/1. All196 identities/
1568 hashes/118 unchanged proof hashes across2 pairs reconcile;3 genuine
records are retained. Canonical86/0, native complete tag/register-boundary
coverage and lint/formats pass. No full982-control/native191-test or performance
replay. Pending ownership and encoder roundtrip remain separate obligations.

## Qualified encoder word overflow

The actual overflow merge/serializer/suffix producers refine the unchanged
canonical low-first sequence model. The first64 bits and exact retained
suffix reconstruct the complete buffered-plus-field sequence through
`bit_overflow_proofs::partition`, including count/field widths0..64 and
totals64..128. No independent new bit-order model is introduced.
Fresh2548/d644 qualifies1138/0 with175 bindings; eight controls pass2 equivalent
1138/0 and6 semantic rejections1137/1. All192 identities/1536 case hashes
reconcile;3 genuine records are retained. Canonical81/0,41 native encoder
tests, release/debug-counter boundary tests, public priming regressions and
lint/formats pass. No full974-control/native190-test or performance replay.
Pending ownership, complete methods and real field producers remain open.

## Qualified encoder nonoverflow append

The actual `send_bits` nonoverflow branch refines canonical low-first
concatenation through `bit_append::append`. The clean-field/read-agreement
bridge reuses the unchanged reader-state semantics rather than introducing
an encoder-specific bit model. Exact numeric word/count results and preserved
preceding bits accompany clean-upper-bit preservation.
Freshbf1f/e56d qualifies1134/0 with173 bindings; five controls pass1 equivalent
1134/0 and4 semantic rejections1133/1, with189 identities/945 case hashes
reconciled and3 genuine records retained. Canonical77/0, normal/debug native
count/width matrices and lint/formats pass. No full966-control/native188-test
or performance replay. Field producers, overflow and Pending ownership remain
separate obligations.

## Qualified encoder byte flushing

The actual serializer and flush/alignment producers refine the unchanged
RFC1951 low-first `bit_specs::input_bits`/`buffered_bits` semantics. Byte
representation reuses `crc_word_specs::little_endian`; the independent
`bit_flush_proofs::word_bits` theorem connects that representation to the
canonical bit model. Prefix and padding theorems establish exact byte selection,
while state contracts establish the remaining suffix and final-octet usage.

Freshd2ab/4bdf qualifies1132/0 with172 bindings. Eleven controls pass3
equivalent1132/0,7 direct1131/1 and paired1127/5 rejections. Paired seven-bit
stride corruption survives producer-only5/0 but the independent bit-order
theorem rejects0/1. All186 identities/2046 case hashes/112 unchanged proof
hashes across2 pairs reconcile;3 genuine records are retained. Canonical75/0,
native38 encoder tests,3 debug-boundary tests, public priming regressions and
lint/formats pass. No full961-control/native187-test or performance replay.
Pending ownership, complete methods and caller-entry invariants remain open.

## Qualified encoder priming insertion

Actual masked register insertion refines the existing RFC1951 low-first
`bit_specs::buffered_bits` sequence, preserving preceding bits and zero unused
bits with exact word/count results. `encoder_prime_proofs::masked_read`
connects the mask to the requested original value bits; it does not introduce
a second bit-order model. Canonical bit/reader-state dependencies pass63/0.
Fresh48d8/44ac qualifies1120/0 with167 bindings and seven selected controls:
2 equivalent1120/0,5 semantic rejections1119/1. All183 source identities/
1281 case-input hashes reconcile;3 genuine records are retained. Public
regressions in debug/release and lint/formats pass. No full950-control,
native-suite or performance replay. Full priming-loop entry establishment,
Pending ownership and encoder roundtrip remain open.

## Qualified scalar CRC word reduction

The actual word-table reduction now equals canonical `raw_update(0, bytes)`.
The proof uses shift composition/linearity to maintain the weighted contribution
of the consumed byte prefix, rather than defining CRC meaning by the table.
The actual static initializer discharges every table-cell premise through the
existing generic constructor. No canonical CRC model or trust boundary changes.

Fresh4f52/c71d qualifies1029/0 with154 bindings and nine selected controls.
All162 source identities/1458 case hashes/94 unchanged proof hashes across two
pairs reconcile;3 genuine records are retained at
`verus\evidence\2026-11-16-crc-word-*`. Canonical focus108/0, nineteen native
CRC tests and qualified lint/formats pass. The independent weighted-prefix
lemma rejects paired high-byte OR corruption0/1 outside the ASCII check vector.
Native outer word-state, endian/alignment and braid joins remain open.
Only Windows x86-64 is qualified; no full875-control or full178-test replay.

The subsequent seed-injection work adds `crc_word.rs` as a representation
model: little-endian octets, residual seed bytes and their XOR injection.
These are not new CRC semantics. Six lemmas now prove correspondence to the
existing byte recurrence and bind the native wide-XOR caller. Fresh72c4/0817
qualifies1047/0 with155 bindings and nine controls. All164 identities/1476
case hashes/96 unchanged proof hashes across two pairs reconcile;3 genuine
records are retained at `verus\evidence\2026-11-16-crc-word-seed-*`.
Focus126/0, native20 CRC tests and qualified lint pass; the independent
word-byte theorem rejects paired low-byte loss3/1. Native byte conversion
and complete word iteration remain open. No full884-control/179-test replay.

The actual byte producer and complete single-word update now qualify4db8/e40e:
1053/0 with157 bindings, canonical132/0, native20 and qualified lint/formats.
The independent encoding theorem uses the pinned vstd exported open-encoding
bridge and covers all eight bytes plus the four-byte prefix; it does not add
a local trusted intrinsic specification. Both paired order reversal and upper
word truncation pass producer-only refinement1/0 but fail this theorem3/1.
Seven unrestricted controls pass;166 identities/1162 hashes/147 unchanged
proof hashes across three pairs reconcile. Three genuine records are retained
at `verus\evidence\2026-11-16-crc-word-bytes-*`.
No full891-control/179-test or performance replay; outer word iteration and
native endian/alignment/braid joins remain open.

The outer word-stream model flattens native word encodings and independently
sums each lane seed shifted through its own and all following words.
Byte concatenation, seed-XOR transport and lane advancement establish the
actual indexed loop, including zero contribution for missing/excess lanes.
Single- and distinct-two-lane properties independently constrain the model.
Paired first-lane reuse passes producer-only refinement1/0 but fails the
unchanged two-lane property1/1.
Fresh3d0c/5d0e qualifies1070/0 with159 bindings and nine controls:
2 equivalent1070/0,5 incorrect1069/1, weighting1067/3 and paired first-lane1068/2.
All169 identities/1521 hashes/100 unchanged proof hashes across two pairs
reconcile;3 genuine records are retained at
`verus\evidence\2026-11-16-crc-word-stream-*`.
Canonical focus147/0, model termination2/0, native21 and qualified lint/formats
pass. The native little-endian identity is verified without a trusted intrinsic
stub. Big-endian normalization, aligned input ownership, the generic braid
cache and actual accumulation remain open. No full900-control/native180-test
or performance replay is claimed.

The actual braid row now qualifies2eb1/21af at1074/0 with160 bindings.
Its conditional table-row contract gives each lane's exact canonical
polynomial contribution and residual word, without cross-lane interference.
The padded weighted-prefix theorem is derived from the existing word theorem
and shift algebra; no new polynomial reference model is introduced.
Canonical153/0, native22 and qualified lint/formats pass. Nine controls pass
2 equivalent1074/0 and7 incorrect1073/1;171 identities/1539 hashes reconcile.
Three genuine records are retained at
`verus\evidence\2026-11-16-crc-braid-row-*`.
There are no paired edits in this tranche and no full909-control/native181-test
or performance replay. The table-row premise still needs actual cache supply;
complete block accumulation and outer braid composition remain open.

The actual public scalar configuration's generated five-lane cache/getter
now qualifies2265/2e57 at1077/0 with161 bindings. Its complete table-cell
contract follows from the existing generic constructor and unchanged
canonical polynomial model. Both scalar entry routes use that cache;
internal4/5/6 test variants still exercise the same generic algorithm.
Canonical156/0, native22 and qualified lint/formats pass. Five controls pass
2 equivalent1077/0 and3 incorrect1076/1;172 identities/860 hashes reconcile.
Three genuine records are retained at
`verus\evidence\2026-11-16-crc-braid-cache-*`.
No cache oracle, public API narrowing, paired edits, full914-control/native181-test
or performance replay. Complete block/outer composition and physical
aligned-input ownership remain open.

Complete actual block composition now qualifies7e77/3748 at1090/0 with163
bindings. Its residual-byte correspondence remains independent of the actual
row shift and rejects a paired seven-bit producer/contract/model corruption.
Canonical169/0, native23 default and host-supported AVX2 tests, lint/formats
pass. Ten unrestricted controls pass3 equivalent1090/0,6 incorrect1089/1 and
paired corruption1087/3;175 identities/1750 hashes/104 unchanged proof hashes
across2 pairs reconcile. Three genuine records are retained at
`verus\evidence\2026-11-16-crc-braid-block-*`.
No full924-control/native182-test or performance replay. Outer braid/merge,
physical aligned-input ownership and public dispatch remain open.

Actual typed-word braid composition now qualifies453b/a918 at1110/0 with164
bindings. Positive-shift prefix induction and exact final seed relocation
establish canonical raw CRC over the entire supplied word sequence.
Canonical189/0, native24 default/host-supported AVX2 and lint/formats pass.
Eleven controls pass3 equivalent1110/0,7 incorrect1109/1 and paired first-lane
corruption1105/5;177 identities/1947 hashes/106 unchanged proof hashes across2
pairs reconcile. Three genuine records are retained at
`verus\evidence\2026-11-16-crc-braid-stream-*`.
No full933-control/native183-test or performance replay. Fragment/complement
composition is next. Physical alignment/representation is not an assumed
oracle: the actual `align_to` call is unsupported by the verifier pin.

Actual fragment/complement/default-cache composition qualifiese25a/4271 at
1114/0 with166 bindings. The independent all-seed empty-update identity
rejects a paired nonzero-seed error despite producer-only refinement and an
unchanged zero-seed check vector. Canonical193/0, native25 default/AVX2 and
lint/formats pass. Ten controls pass3 equivalent1114/0,6 incorrect1113/1 and
paired corruption1112/2;179 identities/1790 hashes/108 unchanged proof hashes
across2 pairs reconcile. Three genuine records are retained at
`verus\evidence\2026-11-16-crc-braid-fragments-*`.
No full943-control/native184-test or performance replay. The actual unsafe
byte-to-word partition, public dispatch and other target correspondence remain
outside the fragment theorem.

## Qualified actual distance source/state join

`payload_distance.rs` retains the read/drop witness, complete root-plus-leaf
counter update and exact metadata outcome. Its independent source relation
uses the canonical symbol length for both stream consumption and `back`,
rejecting a paired executable/model reintroduction of B07 (focused1/1).
The actual two call sites pass canonical2/0 and native167/public4+3+2.
Freshabb5 passes905/0 with131 bindings; eighta5b3 controls pass3 equivalent905/0
and5 semantic904/1. All124 identities/992 hashes/70 unchanged proof hashes
in two pairs reconcile. Three genuine records are retained under
`verus\evidence\2026-11-16-payload-distance-*`; no full731 replay is claimed.
Integrated distance-extra models pass canonical9/0, including source distance
1..32768, producer bounds, exact field/state frames and optional strict-limit
routing after completion. Policy references the pinned native DistExt behavior;
independent obligations require acceptance at equality and when disabled.
Fresh617e acceptance passes914/0 with132 bindings; nine997c controls pass3
equivalents/6 semantic rejections. All127 identities/1143 hashes/72 unchanged
proof hashes in two pairs reconcile, with3 genuine records retained under
`verus\evidence\2026-11-16-distance-extra-*`. Native strict checking remains disabled; wrapper-window
compliance and global State/history remain open. Integrated match-segment
models pass canonical7/0, including an independent circular-history source
mapping and a distance-producer bridge that derives invalid-hole exclusion;
paired origin corruption fails4/3 against unchanged proof inputs.
Native169/public4+3+2+1 and qualified lint/formats pass. Freshaa1a acceptance
passes921/0 with133 bindings; nine8adc controls pass3 equivalents/6 semantic
rejections. All131 identities/1179 hashes/74 unchanged proof hashes in two
pairs reconcile;3 genuine records are retained under
`verus\evidence\2026-11-16-match-segments-*`. Integrated literal-output models
pass canonical4/0; independent append/storage-frame theorems reject paired byte
and tail corruptions2/1 and3/1. Native170/public4+3+2+1 and qualified lint/formats
pass; fresh60a8 acceptance passes925/0 with134 bindings. Nineb523 controls pass3
equivalents/6 semantic rejections;135 identities/1215 hashes/114 unchanged
proof hashes in three pairs reconcile, with3 genuine records retained under
`verus\evidence\2026-11-16-literal-output-*`.
Raw ownership and writer-capacity establishment are not covered.
Scalar forward-copy models are now used by both actual Writer forward loops:
canonical6/0 covers initialized-prefix extension, exact storage frames and an
independent RFC backreference recurrence. Fresh1078 passes931/0 with135 bindings;
ten9381 controls pass3 equivalent931/0,5 semantic930/1 and paired927/4 plus928/3.
All138 identities/1380 hashes/117 unchanged proof hashes across three pairs
reconcile;3 genuine records are retained under
`verus\evidence\2026-11-16-match-copy-*`. Native171/public4+3+2+1 and qualified
lint/formats pass. No full768 replay.
The integrated nonoverlap fallback reuses this model and the pinned upstream
copy_within contract: canonical3/0 and native172/public4+3+2+1 plus qualified lint/
formats pass. Fresh3648 passes934/0 with136 bindings; nine8b0f controls pass
3 equivalent934/0,4 semantic933/1 and paired929/5 plus931/3. All140 identities/
1260 hashes/120 unchanged proof hashes across three pairs reconcile;3 genuine
records are retained under `verus\evidence\2026-11-16-match-nonoverlap-*`.
No full775 replay. The proof includes planner-result entry bounds.
The integrated borrowed-slice model specifies replacement by the exact source
sequence between unchanged storage regions. Its semantic dependency includes
`literal_output_specs::prefix`/`initialized`; the window composition additionally
uses `payload_match_specs::window_origin`/`window_history` and the established
physical-index correspondence. Raw slice conversion remains outside this join.
Canonical4/0 and native173/public4+3+2+1 plus qualified lint/formats pass.
Initial6439/e422 is unqualified after an equivalent association failure;
checked upstream concatenation associativity repairs only the ghost proof.
Fresh95af passes938/0 with137 bindings; nine1e57 controls pass3 equivalent938/0,
4 semantic937/1 and2 paired936/2. All143 identities/1287 hashes/123 unchanged
proof hashes across three pairs reconcile;3 genuine records are retained under
`verus\evidence\2026-11-16-output-copy-*`. No full784 replay.
Physical Window/Writer ownership and chunk/vector backends remain outside
these claims. The original fill expression is unsupported by the pinned
verifier; the subsequently qualified production replacement below uses a
checked loop, not project-local trust.

## Qualified window metadata and byte-history join

`window_metadata.rs` specifies actual split selection, min(capacity,
old_have+length) retention and modular cursor advancement. The proof surface
also includes independent conditional-wrap and available-space accounting.
Canonical7/0 and fresh693e945/0 with140 bindings pass; elevena44a controls pass
3 equivalent945/0,6 semantic944/1 and2 paired942/3.
All147 identities/1617 hashes/126 unchanged proof hashes across three pairs
reconcile;3 genuine records are retained under
`verus\evidence\2026-11-16-window-metadata-*`. Targeted window5/public match1
and qualified lint/formats pass; no full795 replay.
This establishes append preservation under the incoming invariant, not its
actual constructor/reset/unsafe-setter or raw-ownership establishment.

The integrated `window_copy.rs` model specifies exact byte-region replacement.
Five checks pass, including preservation of padding and chronological suffix
history for full and partial/wrapped appends. Its semantic dependencies are
the qualified window metadata and payload-match chronological ring model.
The history theorems inspect the copy relation directly, independently of
the separate storage-frame theorem. Each rejects paired source/model byte
corruption0/1. Fresh371f passes950/0 with141 bindings; ten7f51 controls pass
3 equivalent950/0,5 semantic949/1 and paired946/4 plus947/3. All150 identities/
1500 hashes/129 unchanged proof hashes across three pairs reconcile;3 genuine
records are retained under `verus\evidence\2026-11-16-window-copy-*`.
Six named native window tests/public match1 and qualified lint/formats pass;
no full805 replay. Raw wrapper induction and checksum-copy backends remain open.
The actual Writer append composition reuses the physical-copy and initialized
prefix models, without a new local model. Both borrowed-copy callers execute it.
Canonical and equivalent-source focus pass1/0; freshe016 qualifies951/0 with142
bindings. Ninec151 controls pass3 equivalent951/0,4 semantic950/1 and paired
948/3 plus949/2;151 identities/1359 hashes/129 unchanged independent proof
hashes across three pairs reconcile. Three genuine records are retained under
`verus\evidence\2026-11-16-output-append-*`. Initialfdb4/9729 remains unqualified;
checked extensionality repairs the equivalent-control failure without changing
models, contracts or executable behavior. Targeted native/public regressions
and qualified lint/formats pass; no full811 replay.
Actual unchecksummed Window dispatch now executes the composition of existing
copy/history and metadata relations. Canonical and equivalent-paired focus
pass1/0; fresh7f3c qualifies952/0 with143 bindings. Nine5e74 controls pass
3 equivalent952/0,4 semantic951/1 and paired948/4 plus949/3;152 identities/
1368 hashes/129 unchanged independent proof hashes across three pairs reconcile.
Three genuine records are retained under `verus\evidence\2026-11-16-window-append-*`.
Initial5080/ba93 remains unqualified; local history assertions and an isolated
empty-copy identity proof repair equivalent-case resource exhaustion without
changing models, contracts, executable behavior or budgets. Seven named window
tests/public match1 and qualified lint/formats pass; no full817 replay.
Constructor/raw ownership and checksum-copy backends remain open.

The actual scalar match append reuses `match_copy`'s RFC repeated-prefix model
and initialization/frame contracts, composing the reported filled count with
the physical loop. The extent helper and planner-entry bridge make their
capacity/slack premises explicit. Canonical3/0 and eleven focused controls pass.
Fresh4023 qualifies955/0 with145 bindings; eleven65b3 controls pass3 equivalent
955/0,6 semantic954/1 and paired950/5 plus952/3. All154 identities/1694 hashes/
132 unchanged independent proof hashes across three pairs reconcile;3 genuine
records are retained under `verus\evidence\2026-11-16-match-append-*`.
Seven named Writer tests/public match1 and qualified lint/formats pass;
no full825 replay. Physical entry and remaining backends stay open.
The integrated match-progress proofs establish arbitrary split/overlap induction
and both window/current-output prefix joins, plus remaining/mark accounting.
Focus6/0 passes; paired constant-source corruption is independently rejected
by the split and window-segment theorems0/1 each. Both native Match branches
use the checked remaining-length/mode update. Fresh56d6 qualifies961/0 with146
bindings; twelve5b47 controls pass4 equivalent961/0,4 semantic960/1 and paired
954/7, two958/3 and959/2. All156 identities/1872 hashes/270 unchanged independent
proof hashes across six pairs reconcile;3 genuine records are retained under
`verus\evidence\2026-11-16-match-progress-*`. Public match1/mark2 and qualified
lint/formats pass; no full831 replay. Complete raw State and public streaming
induction remain open.

The actual distance-one fill reuses the existing RFC repeated-prefix,
initialization and storage-frame models. Both Writer sites execute its
count-plus-copy helper with the original operation order. The production loop
has an explicit length-preservation invariant and decreasing remaining length;
an unchanged-state `continue` is rejected specifically by termination checking.
Canonical3/0 and all twelve focused controls pass. Fresh2676 qualifies964/0
with148 bindings; twelvee654 controls pass3 equivalent964/0,7 semantic963/1
and paired957/7 plus961/3. All157 identities/1884 hashes/135 unchanged independent
proof hashes across three pairs reconcile;3 genuine records are retained under
`verus\evidence\2026-11-16-match-fill-*`. Seven Writer tests/public match1+mark2
and qualified lint/formats pass; no full840-control or full176-test native replay.
The deliberate replacement matches the original in6993 native cases and
normalized48-line optimized assembly on Rust1.99.1 x86_64-pc-windows-msvc.
Both emit `memset`; this is neither a timing benchmark nor a cross-platform
performance result. Raw entry, remaining backends and public streaming
induction remain open.

The actual Window initial/reset metadata producers establish zero retained
count/cursor and the ordinary window invariant for every logical capacity.
An independent theorem derives empty chronological history for arbitrary
storage; no zero-filled-buffer premise or new model is introduced.
Canonical10/0 and ten focused controls pass. Fresh70a6 qualifies967/0 with150
bindings; tene0e2 controls pass3 equivalent967/0,4 direct966/1, history-model963/4
and two paired962/5. All157 identities/1570 hashes/135 unchanged independent
proof hashes across three pairs reconcile;3 genuine records are retained under
`verus\evidence\2026-11-16-window-entry-*`. Initial71d8/9473 remains unqualified
after a diagnostic-file mismatch, corrected without changing the mutation.
Eight Window tests/public match1+mark2 and qualified lint/formats pass;
no full847-control or full177-test native replay. These are metadata producers,
not proofs of raw-pointer construction or cloning. Callback partial `set_have`
uses a different state/history discipline and cannot assume the ordinary
append invariant.

The CRC generator algebra preserves the independent linear `shift_bits`
recurrence and schoolbook reflected product. Finite coefficient decomposition
proves right identity and commutativity; shift composition and linearity then
give `product(shift_bits(ONE, n), value) == shift_bits(value, n)` for arbitrary
natural n, and `product(POLYNOMIAL, value) == shift_bits(value, 32)`.
No ring law, irreducibility or cached-power oracle is assumed.
Fresh ed6a qualifies992/0 with150 bindings; tenb6b6 controls pass three
equivalents and seven intended rejections. All157 identities/1570 case hashes/
90 unchanged independent proof hashes across two pairs reconcile;3 genuine
records are retained under `verus\evidence\2026-11-16-crc-generator-algebra-*`.
Canonical61/0, explicit CRC scope71/0, two independent function-only0/1
rejections and three native CRC combine regressions pass. No full855-control
or full177-test native replay. These25 additional checks do not establish the
actual cached powers, binary generator, checksum concatenation or dispatch.

The subsequent actual-cache/generator result is qualified at4110/e0d5:
1025/0 with153 production bindings and fourteen selected controls. The actual
cached values are checked, not copied into a trusted oracle. Squaring and wrap
give the32-index period; residual-shift conservation connects the actual binary
loop to `shift_bits(ONE, n * 2^k)`, with at most64 iterations and a checked index
entry bound. Public generation discharges that bound at k3 for all `u64` lengths.
Independent raw concatenation and affine seed transport connect the actual Rust
combine kernel to checksum concatenation: first seed arbitrary, second seed zero,
with second length represented by `len2`. All158 identities/2212 case hashes/
92 unchanged independent proof hashes across two pairs reconcile;3 genuine
records are retained under `verus\evidence\2026-11-16-crc-cache-*`.
Canonical104/0, independent table0/1 and seed2/1 rejections, three native CRC
combine regressions and qualified lint/formats pass. No full866-control or
full177-test native replay. Optimized word/braid/ISA/dispatch and C-ABI joins
remain separate.

## Qualified native symbol and extra-field interpretation

`payload_state.rs` separates native flag/frame semantics from RFC symbol-number
semantics, including EOB priority and reserved-symbol rejection. The actual
literal reader/drop/metadata composition retains its decoded-code witness and
exports the non-hole source-to-mode relation. Both distance metadata helpers
are native call sites; complete distance read/`back` composition is still open.
`payload_extra.rs` now drives both LenExt sites, with exact partial/raw/cache/
stream frames, literal-producer entry bounds, RFC length3..258, `was` updates
and next-distance `back`<=20. Canonical25/0 and native166/public4+3+2 pass.
Independent source accounting rejects a paired short-drop corruption11/1.
Checked commutativity repairs the first equivalent-control failure. Fresh7fe7/
nineae71 pass, but the live-source audit rejects the later B07 native mark fix.
Fresh233f passes903/0 with130 bindings; seventeen5d88 controls pass6 equivalent903/0
and11 semantic902/1. All121 identities/2057 hashes/136 unchanged independent
proof hashes in four pairs reconcile. Three genuine records are retained under
`verus\evidence\2026-11-16-payload-state-extra-*`; no full723 replay is claimed.
Prior failed or source-drifted runs are not current qualification.

## Qualified actual source-prefix consumption

`payload_decode.rs` retains the pre-drop reader witness and exact raw shift,
count and remaining-stream relation. The independent theorem uses the canonical
symbol length, rather than merely repeating the executable drop expression.
The actual three slow call sites now invoke this read/drop composition.
Canonical focus2/0, freshb70c878/0 with125 bindings and native162/public4+3 pass.
Eight51cd controls pass3 equivalent878/0 and5 semantic877/1;114 identities/
912 hashes/64 unchanged proof hashes in two pairs reconcile, with3 genuine
records retained under `verus\evidence\2026-11-16-payload-decode-*`.
No full706 replay is claimed. Non-hole source interpretation is
proved; invalid-hole rejection, complete State/history and ownership are not.
Subsequent state interpretation is integrated as recorded above.

## Qualified root/child symbol composition

`payload_symbol.rs` retains one root-stage witness and, when selected by the
unchanged literal/distance predicate, the exact child-stage relation.
The same-source reader consumes no bits and returns the selected code plus
its root-bit contribution. Actual fixed and dynamic producers establish its
readiness. An independent three-symbol oracle fixes the full two-level width;
weakening root contribution is rejected even when the executable still verifies.

Fresh9acb passes876/0 with124 bindings; nine0aa5 controls pass3 equivalent876/0
and6 intended875/1. All111 identities/999 hashes and62 unchanged independent
proof hashes in two pairs reconcile;3 genuine records are retained under
`verus\evidence\2026-11-16-payload-symbol-*`. Native161/public4+3 and qualified
lint/formats pass. Actual bit consumption, native interpretation and complete
State/history/ownership joins remain open.

## Qualified child selection and counted-prefix stability

`payload_child.rs` models linked-region readiness, stable root selection,
minimal refill, exact exhaustion and no bit consumption. Its producer theorem
derives readiness from the actual selected canonical link, now exported by
the production root reader. A separate theorem requires a waiting child with
at least seven counted bits to finish after one supplied octet.

Fresh0b5a passes866/0 with123 bindings; ten c241 controls pass3 equivalent866/0,
4 intended865/1 and3 intended864/2. All108 identities/1080 case hashes reconcile;
3 genuine records are retained under `verus\evidence\2026-11-16-payload-child-*`.
The original root-link mutation now rejects a small checked structural-link
lemma instead of exhausting the solver in the combined loop. Models, mutations
and budgets are unchanged;7e3e remains unqualified. Native160/public4+3 and
qualified lint/formats pass. Full symbol/State/history/ownership joins remain open.

## Qualified payload root selection and minimal refill

`payload_root.rs` specifies root readiness, exact register fill/accounting,
first-ready lookup and exhaustion, with canonical direct/link meaning.
Its `skipped` relation records a not-ready witness for every earlier octet
boundary. The separate short-root theorem requires exactly one supplied octet
from an empty buffer; the weakened-minimality control fails that obligation.
Producer lemmas connect canonical tables, actual constructors and fixed getters
to the reader's root-cell bounds.

Actual slow literal/distance loops use the shared reader. Fresh1b6c passes860/0
with122 bindings; selected1e92 passes2 equivalent860/0,3 incorrect859/1 and
3 incorrect858/2. The audit reconciles105 identities/840 case-input hashes;
3 genuine records are retained hash-identically under
`verus\evidence\2026-11-16-payload-root-*`. Native158/public4+3 and final focused2
payload tests pass. Child-table consumption, symbol interpretation, history and
State/pointer ownership remain open.

## Qualified per-call wire/header/constructor relation

`header_transition.rs` connects the existing independent RFC1951 section3.2.7
count, alphabet and symbol relations to `HeaderStep`, then to actual native
Mode/count/table/used metadata. `header_tables::wire_install` uses one completed
parser boundary, including its workspace, for the constructor composition.
The actual production functions export these relations for every returned
outcome; no accepted-tree assumption or success-only premise was added.
The count relation retains its documented zlib compatibility profile.

These are per-call relations under the header/cache invariants. Complete public
cross-call induction, raw-pointer ownership, general dispatch and payload/history
semantics remain open. Subsequent payload-root files are not included in this
frozen qualification.

Focus18/0 and fresha4da854/0 with121 bindings pass. All eight selected controls
atcadc pass:2 equivalent854/0 and6 intended853/1 rejections for altered counts,
alphabet extent, availability, native mode, parser workspace or completion.
The audit reconciles102 identities/816 case hashes;3 genuine records are
retained SHA256-identically under `verus\evidence\2026-11-16-header-wire-*`.
Native23/public4+3 and qualified lint/formats pass. The unchanged obligation
count reflects stronger existing contracts. No full673 replay is claimed.

## Qualified completed-header constructor composition

`header_tables.rs` specifies both constructor outcomes against the existing
RFC-grounded canonical-table model, not an accepted-tree premise. Literal
rejection preserves both metadata tables and the distance storage. Distance
rejection retains the successful literal table/root/used count and workspace,
while preserving the old distance metadata. Success relates both installed
tables to the parsed length subranges with the actual intermediate workspace
as the existential witness, and establishes Len_/Len/Dist and the used-cell sum.
Zero-distance fallback remains in the domain.

The actual safe production `header_tables::install_header_tables` checks that
relation. `read_header_and_tables` obtains its premises from actual phase
completion, retains reader conservation/cache and suspension guarantees, and
frames literal/distance storage when no constructor is called. The outer
existential boundary describes the completed phase; it is not itself a full
native wire-input-to-tree refinement. That relation, general dispatch
persistence, physical ownership and payload/history semantics remain open.

Module focus6/0 and fresh4ea4854/0 with121 production bindings pass. All eight
selected controlsdcdbea pass:2 equivalent854/0 and6 intended853/1 rejections.
They discriminate used totals, selectors, error priority, completion gating,
intermediate-workspace provenance and nonconstructor storage frames.
The audit reconciles101 identities/808 case hashes;3 genuine records are retained
SHA256-identically under `verus\evidence\2026-11-16-header-install-*`.
Native23 targeted header tests and public4+3, qualified lint and formats pass.
No new trusted body, admission, accepted-tree assumption or solver-budget increase
was introduced; no full665 replay is claimed.

## Qualified saved header phase and reset producer

`header_state::read_header_state` now receives the actual saved native Mode and
performs its NeedInput assignment. Its contract establishes saved/local equality
and `state_valid` over the saved mode on suspension, and unchanged saved mode for
other outcomes. `reset_header_state` establishes exact Head/Fixed/zero metadata
for arbitrary incoming values; untouched scratch is not assumed to be cleared.
General normal/error dispatch exits, whole reset/copy and physical ownership are
still outside this theorem.

Function focus1/0, fresh-target module focus9/0 and unrestricted70ee848/0 with117
production bindings pass. Native22 targeted header tests, public4+3 and qualified
lint/formats pass. All eight affected controls5dd4 pass:2 equivalent848/0 and6
intended847/1 postcondition rejections. The source audit reconciles99 identities/
792 case hashes;3 genuine records are retained SHA256-identically under
`verus\evidence\2026-11-16-header-persistence-*`. No full657 replay is claimed.

## Qualified native header metadata composition

The production shared `header_state::read_header_state` composes phase decoding
with native Mode/count/selector/root/used updates. Its checked `state_valid`
predicate carries phase validity and the actual `Codes::Codes` selector in
CodeLens. The composition preserves reader conservation/cache, immutable
resumption table/work storage and constructor-ready count/nonzero-EOB facts,
and proves exact suspension/error routing. Error strings are also same-source
checked. No accepted-tree assumption or new trusted body is introduced.

This is the local header transition, not proof of persisted dispatch exits,
reset/copy or physical pointer permissions. Focus11/0 and fresh46ab847/0 with116
production bindings pass. Native21 targeted header tests, public4+3 and qualified
lint/formats pass. All ten affected controls5124 pass:3 equivalent847/0 and7
intended846/1 postcondition rejections. The exact-source audit reconciles99
identities/990 case hashes;3 genuine records are retained SHA256-identically
under `verus\evidence\2026-11-16-header-state-*`. No full650 replay is claimed.

## Qualified actual header-phase transition

The production header dispatcher is now a same-source safe kernel with
count, alphabet and decoded-length phases. Its checked invariant retains the
nineteen-length alphabet/table witness independently of scratch `lens`,
valid counts, root/used/cell bounds, exact completion/EOB conditions and
partial/error storage frames. The dynamic-start producer exports the previously
implicit alphabet-rejection table/work frame. No accepted-tree premise, new
trusted body or solver-budget increase is introduced.

The actual State/BitReader path calls this kernel; native Mode/selector
persistence, reset/copy composition and physical ownership still need their
own joins. Final two-module focus passes4/0. Two split/retry/frame tests,
four public dynamic-header tests, three sync tests, qualified lint and formats
pass. Inventory642 controls/711 anchors/45 pairs/98 inputs preflights.
Fresh stable-source acceptance3a68 passes839/0 with112 production bindings.
All twelve affected controlse5ed qualify:4 equivalent839/0,7 incorrect838/1
and1 incorrect837/2, with intended semantic diagnostics. The exact-source
audit reconciles98 identities and1176 case-input hashes; three genuine
records are retained SHA256-identically under
`verus\evidence\2026-11-16-header-phase-*`. No full inventory replay is claimed.
Findings remain six, all fixed.

## Qualified count-aware CodeLens continuation

The actual native State resumption now passes separate literal/distance counts
through BitReader to a shared `dynamic_resume::resume_dynamic_header` kernel.
Its checked contract composes the existing independent header result for every
compatible stable alphabet with valid-count arithmetic, combined<=316,
completion/nonzero-EOB constructor premises, exact partial storage frames and
reader cache/conservation guarantees. No accepted-tree or successful-return
premise is added. Full State phase-premise establishment, selector persistence
and physical pointer ownership remain open.

Fresh unrestrictedfcb1836/0 passes after focus1/0. All six new controls ataeb1
qualify:2 equivalent836/0 and4 incorrect835/1.97 live/acceptance/frozen/baseline
identities and582 case-input hashes reconcile; no paired case. Three genuine
records are retained hash-identically as
`..\verus\evidence\2026-11-16-counted-resumption-{acceptance,focused-controls,focused-sources}.json`.
Final inventory is634 controls/703 anchors/45 pairs/97 inputs, preflighted
but not fully replayed. Native150, FFI21/1 ignored, qualified lint and both
formatting roots pass. The historical835/628 audit below remains bound tobf63;
it is not transferred to this new source. Findings remain six, all fixed.

## Completed settled-kernel milestone audit

The full628-control replay stopped on its exact-once guard: two older fill
cache anchors also matched the new priming contract. Both now include the
existing fill indentation, preserving semantic mutations and the strict guard.
All697 anchors preflight. New fresh7440835/0 passes; two affected controls pass:
1 equivalent835/0 and1 incorrect832/3.96 identities/192 case-input hashes reconcile,
and genuine records are retained hash-identically in
`..\verus\evidence\2026-11-15-reader-fill-anchor-{acceptance,focused-controls,focused-sources}.json`.
Full restartd405 checked all96 live hashes against7440 but failed on
resource-contaminated suffix rejection834/1. It and failed3b06 remain unqualified.
A checked local proof block isolates the unchanged suffix assertion; pilot742f
now cleanly rejects834/1 without changing any budget or guard.
Fresh post-sync-repairbf63 passes835/0; all eighteen affected controls6a8f pass:
6 equivalent835/0,10 incorrect834/1,2 incorrect833/2.96 identities/1728
case-input hashes and56 unchanged independent proof hashes in2 pairs reconcile.
Three genuine records are retained hash-identically in
`..\verus\evidence\2026-11-15-sync-null-suffix-isolation-{acceptance,focused-controls,focused-sources}.json`.
All697 anchors/96 live hashes preflight; full628 restartd23e passes against
exactbf63 source:
`..\verus\target\controls-reader-kernel-milestone-sync-fixed-d23e8f7e20904c50bb4fd8ddae8dc97c`.
All153 equivalents verify835/0 and475 incorrect controls fail their intended
semantic obligations, without resource/compiler/timeout contamination.
All96 live/acceptance/frozen/baseline identities and60288 final case-input hashes
reconcile;45 paired controls preserve1260 independent proof hashes.
Genuine full records are retained hash-identically as
`..\verus\evidence\2026-11-15-reader-kernel-milestone-full-{controls,sources}.json`;
the genuine acceptance is the retained sync-null-suffix-isolation acceptance above.
Latest complete kernel inventory is835/628 atbf63, superseding820/594 at5d1e.
Native State/pointer
ownership and independent RFC interpretation review remain outstanding.

Native boundary validation passes149 native tests, FFI21/1 ignored, release3,
qualified lint and formatting. Detailed findings and standalone reproduction
artifacts are retained locally and excluded from this checkpoint.
The accepted scalar drain and cache proofs do not establish native pointer joins.

## Qualified stable constructed alphabet exports

The actual alphabet/dynamic-header producer postconditions now expose a stable
existential nineteen-length alphabet satisfying `header_decoding_table` for
the produced table/root. It comes from the real construction snapshot before
scratch lengths are overwritten, not from an asserted identity with final lens.
No input premise, executable statement, semantic model or budget is changed.
State persistence of the alphabet/selector/root invariant and pointer ownership
remain open.

Two unqualified pilots are preserved: a mutation integer type mismatch and a
failed equivalent root-cast normalization. Checked identities resolve all four
witness pilots:2 equivalent835/0,1 incorrect834/1 and1 incorrect833/2.
Fresh def6835/0 passes, but its twelve-control run is unqualified due to a
resource limit on the false alphabet-resume prefix. The same witness guarantee
now occupies a separate postcondition, isolating phase-state refutation;
the prefix pilot cleanly rejects834/1. No guarantee, precondition, budget or
rejection guard is weakened. New fresh ae4f835/0 passes; all twelve controls
pass ate3db:6 equivalent835/0,4 incorrect834/1 and2 incorrect833/2.
96 identities/1152 case-input hashes reconcile, no paired case. Genuine records
are retained hash-identically in
`..\verus\evidence\2026-11-15-stable-alphabet-{acceptance,focused-controls,focused-sources}.json`.
Failed runs remain preserved.
Inventory628 is not fully replayed; no additional confirmed bug.

## Qualified completed-header constructor entries

Both actual completed-header adapters establish the native literal/distance
slice extents and<=15 constructor values from valid counts, combined decoded
prefix and explicit nonzero EOB. Their results use the existing independent
constructor models; no accepted-tree condition is required and storage-frame
rejection semantics are preserved. State still must establish the completion/
count/prefix premises and physical input ownership.

Focus2/0 is partial; fresh fd93835/0 passes. All six controls pass at8326:
2 equivalent835/0 and4 incorrect834/1.96 identities/576 case-input hashes
reconcile, no paired case. Three genuine records are retained hash-identically
in `..\verus\evidence\2026-11-15-completed-header-entry-{acceptance,focused-controls,focused-sources}.json`.
Inventory624 is not fully replayed. Native constructor/error/metadata order is preserved.

## Qualified actual reset continuation

The actual native reset producer has no incoming word/count restriction:
`buffer::reset_bits` establishes zero word/count, an empty sequence and
`cached_suffix` compatibility with every pending sequence. Both assignments
are unchanged and every `BitReader::init_bits` caller uses this same source.
Focus2/0 is partial; fresh f0fa833/0 passes. All three controls pass at5610:
1 equivalent833/0 and2 incorrect832/1.96 identities/288 final case-input hashes
reconcile, with no paired case. Genuine records are retained hash-identically
in `..\verus\evidence\2026-11-15-reader-reset-{acceptance,focused-controls,focused-sources}.json`.
The618-control inventory is not fully replayed; native State/pointer induction
remains open.

## Qualified actual priming continuation

The native priming mask, shifted addition and count increment are compiled and
verified from the same `buffer::prime_bits` body. Its sequence contract appends
the supplied low-first bits to the previous prefix; it is not a loop-mirroring
reference algorithm. A decreasing high-bit induction derives a numeric bound
from `cached_suffix(word, count, Seq::empty())`, permitting a nonoverflow proof
for the original addition. Final clean-cache preservation and count arithmetic
are proved over the original internal bit-width domain, including final64 bits.
Public priming remains capped at16 bits/call and32 total. Native State/ownership
establishment of the explicit internal premises remains open.

Focused32/0 is partial. Fresh unrestricted a40b passes831/0; all six affected
controls pass atd5ce:2 equivalent831/0,3 incorrect830/1 and1 incorrect829/2.
96 identities/576 final case-input hashes reconcile, with no paired case.
Three genuine records are retained hash-identically in
`..\verus\evidence\2026-11-15-reader-prime-{acceptance,focused-controls,focused-sources}.json`.
The615-control inventory is not fully replayed. No new admission, assumption
or budget increase.

## Qualified count/alphabet/header cache continuation

Actual count, wire-length, alphabet-table, alphabet-phase and dynamic-header
producers export initial clean-cache preservation through every exit, without
strengthening preconditions or altering models/runtime statements/budgets.
The wire reader uses its exact aggregate fill/three-bit-drop witnesses;
wrappers compose real producer postconditions. Source constructor rejection
remains possible. This is not a complete native State/pointer proof.

Focused74/0 and initial fresh717e821/0 pass. The first14-control run is
unqualified due to a resource-contaminated false alphabet-table export.
A localized checked cache implication yields a clean820/1 pilot; four wrapper
pilots pass. Second fresh9ff7 passes821/0, but its14 controls are unqualified
because the false resume-prefix rejection hit a resource limit. Local prefix
unfolding and a checked caller implication resolve four resume pilots:
2 equivalent821/0 and2 incorrect820/1. New fresh fa74 passes821/0;
all16 affected controls pass at00fb:7 equivalent821/0,6 incorrect820/1,
2 incorrect819/2 and1 incorrect818/3.96 identities/1536 final case-input hashes
reconcile; no paired case is selected. Three genuine records are retained
hash-identically in `..\verus\evidence\2026-11-15-header-prefix-cache-{acceptance,focused-controls,focused-sources}.json`.
No budget increase or relaxed rejection guard. Inventory is609, not fully replayed.

## Preceding native fast-entry boundary

The new checked arithmetic lemma proves
`final_count / 8 <= advanced` from `initial_count < 8` and
`final_count + consumed == initial_count + 8 * advanced`.
This premise is runtime-checked, not imposed on the public priming input domain.
Actual pointer provenance and the native loop accounting join remain open.

Focused development1/0, native147, FFI20/1 ignored and the targeted release
regression pass. Fresh unrestricted090c passes821/0; all nine affected controls
pass at00c7:4 equivalent821/0,3 incorrect820/1,1 incorrect819/2,1 incorrect818/3.
96 identities/864 final case hashes reconcile, with no paired case; three
genuine records are retained hash-identically. The599-control inventory has
not been completely replayed. Latest complete
inventory evidence remains820/594 at its own frozen5d1e source.

## Canonical semantics

Adler semantic definitions are in `adler32.rs`; none depend on `..\proofs`.
`MODULUS = 65521` and `WORD = 65536` are independent of production constants,
so changing production's modulus alone cannot silently change the reference.

| Definition | Requirement and meaning | Semantic dependencies |
|---|---|---|
| `byte_sum` | RFC 1950 2.2: sum of octets, before reduction | Sequence prefix/last, integer addition |
| `weighted_sum` | RFC 1950 2.2, 8.2: sum of all cumulative byte sums; for `a,b,c`, `3a+2b+c` | `byte_sum`, sequence prefix/last |
| `update(a,b,bytes)` | RFC 1950 2.2: low sum `(a + sum(bytes)) mod 65521`; high sum `(b + len(bytes)*a + weighted_sum(bytes)) mod 65521`; integer packing `high*65536 + low` | Both sums and the two mathematical constants |
| `checksum` | RFC 1950 2.2: initialization `(a,b)=(1,0)` | `update` |
| `low`, `high`, `canonical` | API representation: two 16-bit components, each strictly below 65521 | Bit extraction and `MODULUS` |
| `scalar_update` | Exact existing scalar API behavior, including preserving every seed on empty input | `low`, `high`, `update`; empty noncanonical seeds are compatibility behavior, not an RFC requirement |
| `combine` | Derived concatenation law: subtract the second checksum's initialization once, and account for its byte length | `low`, `high`, modular arithmetic; operands represent checksums initialized with 1 |

`weighted_sum` is defined by a mathematical cumulative sum, independent of
NMAX, unrolling, alignment or machine accumulator widths. Its equivalence to
the RFC's three-byte positional example is checked by
`rfc_three_byte_weighting`. Mathematical recursion is not runtime execution.

## Induction and production joins

`..\proofs\adler32.rs` contains integer packing/splitting, prefix steps and
bounds, concatenated sums, delayed-reduction overflow bounds, modular
normalization, and combine formula/reduction lemmas. They depend on the
canonical semantics, not conversely.

`sum_bounds` bounds the byte sum by `255*n` and twice the weighted sum by
`255*n*(n+1)`. `delayed_bounds` derives 32-bit safety for all bytes with
`n <= 5552` and both initial components at most 65535, including noncanonical
seeds. The worst-case unreduced second sum is 4,294,773,495, below
`u32::MAX = 4,294,967,295`.

The actual scalar caller discharges its short-kernel and block-kernel
preconditions. Each 5552-byte block composes through `update_concatenation`;
the final remainder uses the same production kernel. The eight-byte kernel
checks the precondition of every existing `get_unchecked` access. The
sixteen-byte kernel composes two inlined eight-byte kernels. The remaining
loops carry explicit decreasing byte counts.

Requirement-facing model theorems are `rfc_initial_value`, `rfc_byte_step`,
`rfc_three_byte_weighting`, and `checksum_concatenation`. The latter plus the
actual scalar and combine contracts establishes the concatenation result for
real scalar-produced checksums whenever the length fits the public `u64`
parameter. It does not prove a SIMD checksum producer or the dispatch wrapper.

## Accepted constructor ownership and development table progress

`constructor_pages.rs` joins physical page descriptors to frozen source
openings and sorted workspace positions. Its epoch bounds the last available
opening witness; later live histogram changes do not replace old snapshots.
`emission_region` selects root storage or the source's owned wire-root page.
The conservative `backing` domain preserves `2^max` root-only buffers and
uses `2^root+2^max` for linked trees; production1332/592 sufficiency is not
inferred from that larger bound.

Fifteen proof functions, including a two-page population-retention witness,
pass fresh canonical verification637/0 at ownc4be. They include
source/key provenance, fresh slots, short-leaf/link exclusion, emitted-region
bounds and existing emitter-contract frames. Their registration brings the
canonical inventory to82 inputs and104 production/166 proof bindings.
The12 canonical focused controls pass with82 identities and984 case-input
hashes audited. All434 full controls pass at
`controls-c9d79a27cc1a4940933d7fe85b1467b9`:79 equivalent/355 incorrect
cases, with82 own identities,35588 final hashes and693 unchanged independent
proof hashes in33 paired controls audited. Live sources matched at that audit;
subsequent sources differ.
The ownership snapshot is now qualified at ownc4be637/434.
Later live edits are not qualified by that replay.
Earlier four isolated model-only
controls also preserve the independent proof text.

The current repeat-parser isolation candidate passes fresh unrestricted814/0
at own8a92:95 inputs,106 production/288 proof bindings. Full586 at2ebd stopped
on the paired equivalent repeat-width edit's resource-only813/1 in
`read_repeat_extra`, with no qualified aggregate or45-pair audit.
Function-local prover isolation uses the existing pattern, without changing
runtime, models, domains, original mutations or solver budgets.
The original paired pilot is in progress; whole-inventory qualification
remains637/434.

The preceding active-key candidate passes fresh unrestricted814/0 at own216b:
95 inputs,106 production/288 proof bindings. The full585 at6ad0 stopped on
an active-key invariant failure plus resource exhaustion. A checked ghost
equality after the actual assignment isolates that producer obligation;
the original bad mutation now gives clean813/1 at the assertion. Only that
case's diagnostic matcher changes from invariant to assertion failure, based
on its genuine41dd log; compile/resource guards are unchanged. A new
equivalent active-key control brings preflight to586 controls/655 anchors/
45 pairs/95 inputs. All17 focused controls pass at7795:6 equivalent814/0,
7 incorrect813/1,1 incorrect812/2,1 incorrect811/3 and2 incorrect809/5.
Their95 identities/1615 hashes/54 unchanged proof hashes in two pairs reconcile;
retained records are hash-identical. All34 production inputs match the
native-checked source. Native146, qualified Clippy and
both formatting roots pass. Runtime, models, domains and budgets are unchanged.
Full586 at `controls-2ebd67d84245411ba688ba93ad64a32e` stopped on the paired
equivalent repeat-width edit:813/1 is resource-only in `read_repeat_extra`.
No qualified aggregate or45-pair audit exists. Function-local prover isolation
is being qualified without runtime, model, domain, mutation or budget changes.
Whole-inventory qualification remains637/434.

The preceding histogram-witness candidate passes fresh unrestricted814/0 at
own44b5:95 inputs,106 production/288 proof bindings. Full585 at8fbf stopped
on a computed sharp-histogram path simplifying to false alongside the intended
frontier postcondition failure, without an application summary or qualified
aggregate. Explicit nonnegative frontier certificates and ordinary checked
slot induction now replace both computed path assertions. The unchanged
complete-path theorem supplies their path obligations; the exact independent
1332/592 storage expectations, model, original controls, runtime, domains and
budgets remain unchanged. All seven original focused controls pass atd451:
2 equivalent814/0,2 incorrect813/1,1 incorrect812/2 and2 incorrect809/5.
Their95 identities/665 hashes reconcile; retained records are hash-identical.
All34 production inputs match native146/quality-checked811/0.
Preflight remains585 controls/654 anchors/45 pairs/95 inputs;
full585 at `controls-6ad0ee52fd504f7f89864cc707f416a7` stopped on an active-key
invariant failure plus loop resource exhaustion at813/1, without a qualified
aggregate or full audit. A local checked active-key cutpoint is being qualified.
Whole-inventory qualification remains637/434.

The preceding closing-arithmetic candidate passes fresh unrestricted812/0 at
own81fc:95 inputs,106 production/286 proof bindings. Full585 atc7c2 stopped
on equivalent-closing-rounding's809/2 independent-certificate/empty-forest
failures, not a runtime defect; no aggregate exists. A universal zero-frontier
charge lemma uses an explicit positive-divisor quotient interval and is
consumed by both inductions. The original equivalent/wrong mutations are
unchanged and pass079d at812/0 and809/3, respectively.
All95 identities/190 hashes reconcile; retained records are byte-identical.
All27 bound production inputs remain identical to native146/quality-checked
811/0. Runtime, contracts, domains and budgets are unchanged.
Full585 stopped at `controls-8fbff9f8460741fe8d8157c46a713a5f` as described
above; no full aggregate or45-pair audit was completed.

The preceding suspended-alphabet producer candidate passes fresh unrestricted
811/0 at ownce1e:95 inputs,106 production/285 proof bindings.
Actual producers now also export NeedAlphabet wire-prefix and untouched
table/workspace facts. The existing `prefix_fits` predicate is opaque, with
explicit unfolding where its bounds/pointwise arithmetic are needed and
derived19-cell extents in isolated loops. A suspension-model cutpoint keeps
the result relation abstract. Predicate meaning, native bodies, contracts/
domains and solver budgets are unchanged. Native146 and quality gates pass.
All585 controls/654 anchors/45 pairs/95 inputs preflight. Four unchanged
wire-prefix controls pass atbb32:2 equivalent811/0,1 incorrect810/1 and
1 incorrect809/2;95 identities/380 hashes audited and retained records
byte-identical. Its585-case whole-inventory replay at
`controls-c7c20c73a71a4fbc82e8a623a14147d7` stopped as described above.
Two preceding attempts
had resource-contaminated rejections, not qualified aggregates. Unsupported
hide probes were removed. Actual State and raw-pointer reader joins remain open.

The preceding header-producer contract candidate passes fresh unrestricted
810/0 at ownd653:95 inputs,106 production/284 proof bindings.
Actual alphabet/dynamic header producers now expose constructed root extent/
cell-width bounds, decoded-prefix bounds and exact Complete/MissingEob
outcomes. Existing bodies, preconditions and solver budgets are unchanged;
the same810 checks now discharge stronger contracts. Native146, qualified
Clippy and both formatting roots pass. All581 controls/650 anchors/45 pairs/
95 inputs preflight; all14 focused export/count/EOB/model controls pass at949a:
5 equivalent/9 incorrect,95 identities/1330 hashes/54 unchanged proof hashes
in2 pairs audited. Retained records are byte-identical and qualify their own
d653 source. Actual State and raw-pointer reader joins remain open.

The preceding production fixed-array caller candidate passes fresh unrestricted
810/0 at ownb42a:95 inputs,106 production/284 proof bindings.
Actual decoder calls now use verified literal/distance adapters, not session
copies. Their1332/592 arrays,288-cell workspace and10/9 roots connect to the
native tight-backing constructor, exact whole-array frames, no-capacity-refusal
and accepted-input success. Conservative/root-only backing, generic288/32
domains and incomplete one-bit outcomes are preserved.
The decoder-state invariant establishing length/cardinality premises across
resumptions and the complete decoder/public theorem are still open.

All146 native tests,19 FFI tests (1 ignored), qualified Clippy and both
formatting roots pass. All577 controls/646 anchors/45 pairs/95 inputs preflight;
all29 caller/native controls pass atab4a:9 equivalent/20 intended rejections,
95 identities/2755 hashes/81 unchanged proof hashes in3 pairs audited.
Retained records are byte-identical; this does not qualify later ownd653 edits.
Preceding807/0 analytic eighteen pass at4d2d:4 equivalent/14 incorrect cases,
94 identities/1692 hashes/54 unchanged proof hashes in2 pairs audited.
The802/0 group eighteen at1bdae have their own equivalent source audit.
The ce1f ledger run stopped on assertion plus resource exhaustion; an equality
cutpoint repairs the unchanged mutation without weakening contracts/budgets.
Fresh808/0 and3202 pilot3 pass with94 identities/282 hashes/27 unchanged proof
hashes in1 pair audited. Retained acceptance/control/source records are
byte-identical. The older full458 run stopped on an inspected wrong-link
assertion matcher. No stopped aggregate or later-source qualification is
claimed; whole-inventory qualification remains637/434 atc4be/c9d7.

The preceding analytic-capacity candidate passes fresh unrestricted802/0 at ownd016:
94 inputs,104 production/279 proof bindings. `capacity_bound.rs` defines
ceiling rounding, its slack and a sparse analytic tail certificate. With
`q=2^(depth-root)`, its value is
`remaining+slack(available,q)+2^(15-root)-q-(15-depth)`.
The certificate covers long-depth states, not the pre-root initial state.
The proof skips zero-charge root levels, derives minimum short-prefix populations
3/6 under286/30 leaf budgets, and rounds even costs down to308/80.
The resulting root-plus-child bounds are1332/592; independent complete paths
attain both forest bounds. Root clamping/root-only and permitted incomplete
one-bit cases connect the result to the typed constructor outcome.
A separate ownership-to-candidate bound does not assume the candidate fits.

The generic288/32 constructor domain is not narrowed. Applying the new bound
to the native loop's conservative backing precondition and proving actual
tight-buffer caller premises remain open. No tight-buffer safety or complete
decoder theorem follows merely from the typed-result exclusion.
All556 controls/625 anchors/45 pairs/94 inputs preflight; both formatting roots
pass. Eighteen group controls replay on this exact source. Analytic run3a8d
stopped on a diagnostic mismatch: the wrong-slack control genuinely rejects
797/5 with `requires not satisfied`. The inspected matcher-only correction
waits for the concurrent source freeze. The later c1c6 run stopped on the
omitted terminal mutation's genuine800/2 assertion diagnostics. The twelve
remaining controls now have a diagnostic-only probe, not qualification.
No stopped or diagnostic-probe aggregate is claimed as qualification.
The preceding00416 group replay stopped on a supposed negative control that
actually verifies773/0: selected first groups already exclude duplicate keys.
It is now classified as an equivalent ordering rewrite, with a separate
incorrect closed upper endpoint. Neither stopped group run has an aggregate.

The preceding group-cost candidate passes fresh unrestricted773/0 at own74a5:
92 inputs,104 production/259 proof bindings. `group_closing` models per-depth
selection, prefix counts and their weighted sum. Proofs inject first-source keys
into depth-closing windows, bounding every processed prefix by forest cost.
A supplied Bellman certificate budget reaches the actual typed no-capacity-error
result for complete trees, with a nonvacuous two-page cost4 witness. This
upper-bound join is now canonical; exact cost equality is not claimed.
All537 controls/603 anchors/43 pairs/92 inputs preflight and both formatting
roots pass. Its seventeen-control runs stopped; the corrected eighteen controls
now replay against the newer802/0 source above.
Concrete large1332/592 certificates and actual tight-buffer caller premises
remain open.

The preceding closing-cost candidate passes fresh unrestricted744/0 at owne34c:
90 inputs,104 production/245 proof bindings. `closing_cost` models finite
states, legal edges, root-boundary closing charges, recursive forest cost and
sparse Bellman certificates. Proofs join closing charges to canonical bucket
boundaries, establish first-long-group alignment and show a same-root leaf
attains every chosen width. Forest bounds hold for every covered histogram path;
a real tiny certificate and exact308/80 witnesses do not establish large maxima.
All520 controls/584 anchors/41 pairs/90 inputs preflight and both formatting
roots pass. All15 closing/Bellman controls pass atcafa:6 equivalent744/0,
2 incorrect743/1,5 incorrect742/2 and2 incorrect741/3.
All90 own identities,1350 final hashes and50 unchanged proof hashes in2 pairs
reconcile; retained genuine records are byte-identical.
Earlier742/0 equivalent-weight witness failures stoppedf7f8/6b1a/5aab.
A quotient-interval helper derives the same costs without weakening contracts;
the unchanged equivalent pilotaf7a passes744/0 with90 identities/90 final hashes
audited and genuine records byte-identical. No stopped aggregate is claimed.
First-source/depth-closure reindexing, large1332/592 certificates and tight-buffer
caller sufficiency remain open.
Separate773/0 development establishes the needed upper-bound join: per-depth
first-source keys inject into closing windows, bounding every processed prefix
by forest cost, with a nonvacuous cost4 witness. A supplied certificate budget
reaches the actual typed no-capacity-error result for complete trees, without
claiming a concrete large certificate. These joins are not exact cost equality
and are now integrated into the newer canonical773/0 candidate, with focused
qualification running.

The preceding histogram-cost candidate passes fresh unrestricted713/0 at ownaef1:
88 inputs,104 production/230 proof bindings. `histogram_cost` removes workspace
and physical-ledger dependencies from the cost, joining selected length buckets,
normalized root keys, first groups, charges and prefix sums. Adjacent detection
and independent width existence are proved. Complete-tree frontier/path coverage
and the minimum-depth leaf budget justify finite search premises and non-raising
root clamp. Inverse path soundness and remaining-leaf capacity are proved too.
Root-only child cost is zero; independent fixtures reject wrong leaf
totals. The actual typed-result no-refusal theorem is conditional on a histogram
budget. That numerical1332/592 budget and tight-buffer caller premises remain
unproved. All505 controls/567 anchors/39 pairs/88 inputs preflight and both
formatting roots pass. All21 histogram controls pass at5e03:8 equivalent713/0,
4 incorrect712/1,7 incorrect711/2 and2 incorrect710/3.
All88 own identities,1848 final hashes and48 unchanged independent proof hashes
in2 pairs reconcile; genuine records are retained byte-identically.
The full505-control replay remains open. The rejected shifted
chained-bound rewrite is retained as a negative control, and the equivalent
rewrite preserves its lower bound. The missing-first-group diagnostic matcher
was updated after inspecting genuine707/2 assertion failures and rerunning fresh
acceptance; neither stopped run has a fabricated aggregate. The subsequent709/0
run at5ea0 stopped on a preprocessing compute failure without a proof summary.
The713/0 fixture is SMT-derived with the same contract and unchanged mutation.
The weak-terminal pilot rejects711/2 at4afa, with88 own identities/88 final
hashes audited.
Earlier separate719/0 development proved the Bellman framework and witnesses
now integrated into the newer744/0 candidate, not the large1332/592 bound.
The session-only DP
probe and two native maximizing witnesses reproduce1332/592, but do not prove
the maxima; first-group/depth-closure and checked finite-bound joins remain open.

The preceding constructor-cost candidate passes fresh unrestricted686/0 at
own8f65:86 inputs,104 production/206 proof bindings.
`constructor_cost` charges only the first long source for each wire-root group,
using canonical populations and stopping widths. A cost-only page/opening
certificate supports induction equating physical child cells to that prefix sum,
without assuming physical placement survives arbitrary page deletion.
The actual typed-refusal bridge derives a strict installed-opening frontier
from the fresh rejected key and includes that candidate in the canonical attempted
extent. An independent two-page witness checks child cost4 and extents6/8 at the
two openings. All484 controls/544 anchors/37 pairs/86 inputs preflight.
All12 focused cost controls pass at2db5:5 equivalent686/0,3 incorrect685/1,
2 incorrect684/2,1 incorrect683/3 and1 incorrect681/5. Its audit reconciles86
own identities,1032 final hashes and46 unchanged proof hashes in two pairs.
The stopped first run's weak-frontier case
rejects683/3 at assertions, not the initially expected postcondition. Its matcher
was updated after inspecting genuine logs and fresh acceptance rerun; no stopped
aggregate was fabricated. The subsequent709/0 candidate integrates the histogram
development but is not qualified by these preceding controls. Numerical1332/592 bounds
and tight-buffer caller premises remain open; runtime code/domains are unchanged.

The preceding constructor candidate passes fresh unrestricted676/0 at own5e47:
84 inputs,104 production/197 proof bindings. `opening_population` independently
derives all16 remaining counts from the original histogram/source position.
`opening_width` selects the stopping width through a stable
`opening_width_candidate` predicate; six new proofs
establish population/width/first-source/certificate uniqueness and normalize
every valid retained window to these mathematical functions. Width existence
and uniqueness are proved under source-valid window premises, not postulated
for malformed contexts. A shared scalar canonical-prefix lemma serves both
fixtures without solver-budget or domain changes.
The named choice predicate and explicit existence/selection joins preserve the
equivalent width-plus-zero rewrite676/0; wrong start/width each reject675/1.
The first stopped attempt and inspected matcher updates are recorded in results,
not treated as completed qualification or additional runtime findings.
All19 focused normalization/firstness/refusal controls pass against5e47:
8 equivalent676/0,6 incorrect675/1,4 incorrect674/2 and1 incorrect673/3.
The audit reconciles84 own identities,1596 final hashes and44 unchanged proof
hashes in two pairs, with genuine records retained byte-identically;
all472 names/530 literal anchors/35 pairs/84 inputs preflight. Both formatting
roots pass, with runtime bodies unchanged from existing native/FFI/Clippy gates.
That snapshot does not prove the aggregate sum; the later686/0 candidate does.
Neither establishes the numerical1332/592 bounds.

The preceding actual constructor candidate passes fresh unrestricted670/0 at
owna0ab:84 inputs,104 production/190 proof bindings.
`first_opening` excludes every earlier sorted long source with the same
canonical wire-root key. Processed-source assignment plus a fresh empty slot
derives it at the real allocation branch. A separate `first_openings` ledger
retains it across the loop without weakening population/epoch ownership.
The typed refusal includes firstness for committed openings and the rejected
candidate. An independent two-page witness accepts the true source positions
and rejects opening one source late with the same key.
All13 focused firstness/refusal controls pass againsta0ab (5 equivalent670/0,
4 incorrect669/1 and4x668/2), with84 own identities,1092 final hashes and44
unchanged proof hashes in two pairs audited. Genuine records are byte-identical.
The inventory
is466 controls/524 anchors/35 pairs/84 inputs, with every literal anchor checked.
The first attempt's bad-ledger mutation had both an assertion failure and loop
resource exhaustion. Explicit ledger identity/firstness cutpoints repair that
same mutation669/1, with84 own identities/84 final hashes audited and no budget
or domain change. The stopped attempts have no fabricated aggregate.
Native144, qualified Clippy and both formatting roots pass. This does not yet
prove aggregate chosen-width costs or production1332/592 storage sufficiency.

The preceding actual general constructor/result candidate passes fresh
unrestricted664/0 at ownfc55:84 inputs,104 production/187 proof bindings.
It lifts the real loop to allocated child pages, preserving the old root-only
domain. The typed result covers empty/invalid inputs, canonical linked
success including the accepted incomplete case, and exact committed
table/workspace plus a rejected candidate/opening witness on capacity refusal.
No rejected page is installed or advanced local layout rolled back.
The independent `no_capacity_error` theorem excludes refusal under backing
whose extent is within the alphabet limit; it does not establish that the
actual1332/592 buffers satisfy the conservative backing premise.
Native144, FFI regressions, qualified Clippy and both formatting roots pass.
All five refusal controls pass againstfc55 (2 equivalent/3 incorrect), with84
own identities,420 final hashes and44 unchanged proof hashes in two pairs audited.
All28 focused controls pass against
preceding660/0 snapshotc8c6 (9 equivalent/19 incorrect), with84 own identities,
2352 final hashes and22 unchanged proof hashes in one pair audited.
Those do not qualify subsequentfc55 changes. Full458 replay/audit runs against
immutablefc55 at `controls-b42fea3c8db54b03b0a2cf8e6bbd6713`, with all84 frozen
baseline hashes reconciled. It cannot qualify subsequent firstness changes.
The superseded7244 full446 run was stopped without a completed aggregate.

The earlier registered `constructor_table.rs` models processed root/child targets,
installed links and unchanged other cells. Initial/emission/allocation steps,
prior-target preservation, target containment, the untouched tail and a
root-only progress corollary first passed actual-source development649/0.
The new selected-target theorem joins physical lookup to canonical matching
for every cached `u64` word; complete progress and ownership imply the
independent `linked_table::table` predicate, including residual bits and
unique alphabet-specific leaves. Two mathematical two-page witnesses pin all
cells/tail and apply the completion theorem. Fresh canonical acceptance7244
passes659/0 with84 inputs and104 production/182 proof bindings.
The actual constructor now maintains generic progress/ownership on its unchanged
root-only domain and derives the legacy corollary and complete linked semantics.
The actual general emitter exports processed progress; the actual successful
allocator exports progress and paired ownership updates from its native
source/context premises. Refused candidates are not installed.
Native144, FFI regressions, qualified Clippy and both formatting roots pass.
All21 focused controls pass against7a0b (7 equivalent/14 incorrect), with84 own
identities,1764 final hashes and22 unchanged proof hashes in one pair audited.
The superseded full446 run against immutable7244 was stopped, with its84 baseline
inputs reconciled but no completed aggregate. That snapshot did not establish
actual general-loop induction; the later candidates above cover it under
conservative backing. Latest fully qualified snapshot remains c4be637/434.

## Accepted frozen page-opening certificates

`page_source.rs` records an opening symbol, sorted position, length and
remaining-population snapshot. `context` requires source/histogram provenance,
valid canonical space, the exact normalized cursor and canonical wire-root
key. `valid_window` adds the chosen width. The definitions do not replay a
constructor or depend on a proof helper; later live counts are not inputs.
`proofs\page_source.rs` proves same-wire-root coverage and the conditional
actual successful-allocation result. The actual constructor must still
establish and retain the context and connect it to its page ledger/storage.

An independent complete six-source fixture pins root2/key1/width1 and
another-root exclusion; a matching native constructor fixture pins both
pages/links/leaves/untouched cells, not a public stream or general induction.
Fresh617/0 at own6f70 has80 inputs and104 production/151 proof bindings.
Native/extracted144 and established package gates pass. All17 focused controls
pass at `controls-971369b5ea204dbf9846c3a15cf48949`;80 identities,1360 final
hashes and80 unchanged proof hashes in four paired cases reconcile, with
genuine records retained. Full426 passes at
`controls-50a1e2d8596246e5b5087dd56b6b18ed`:76 equivalent/350 incorrect
cases. All80 identities,34080 final hashes and660 unchanged independent
proof hashes in33 paired cases reconcile; genuine full records are retained.
The opening-certificate snapshot is6f70617/426; the ownership continuation
above is now qualified at c4be637/434.

## Accepted source coverage through actual allocation callers

The existing `subtable_coverage::source_context` and `in_root` semantics now
flow through the actual native allocation and allocation/link contracts.
For the original source and current remaining population, every same-root
symbol fits the resulting candidate width, whether the capacity policy
accepts or rejects. No new model or replay is introduced, and no input-domain
or executable change is made. Source/population and native-prefix/wire-root
correspondence still need the actual constructor join and a retained
per-page opening certificate.

Fresh612/0 at own75ec has78 inputs and104 production/148 proof bindings;
existing contracts are stronger without adding checked functions.
Native/extracted143 and established package gates pass. All12 focused controls
pass at `controls-17730853e7ce427995b5c42c680b5658`;78 identities,936 final
hashes and76 unchanged proof hashes in four paired cases reconcile.
Genuine records are retained. All417 full controls pass at
`controls-e99f214638e24c5d9a53039370664785`:73 equivalent and344 incorrect.
All78 identities,32526 final hashes and627 unchanged proof hashes in33
paired cases reconcile; genuine full records are retained byte-for-byte.
Latest fully qualified snapshot is own75ec612/417.

## Accepted page ownership and native allocation

`table_pages.rs` is a storage representation, not a constructor replay or
canonical leaf model. Each wire-root slot owns no page or a base/width
descriptor. `cost` counts Code cells, `cells` sums those costs, and `valid`
requires exact root-slot count, total used cells, bounded page extents and
pairwise nonoverlap. Adjacent endpoints may touch. It does not assert that
the backing table is large enough or that a source constructor produced it.

`proofs\table_pages.rs` proves initialization, replacement sums, adjacent
allocation and a49152-cell/u16 budget, preserving root==maximum's root-only
case. The actual native allocator supplies the conditional successful
ledger update; the old valid ledger/empty slot remain caller premises.
Private ghost fixtures pin wire order0,2,1,3 and the structural maximum,
not accepted source inputs. Fresh612/0 at own47c1 has78 frozen inputs and
104 production/148 proof bindings. Native/extracted143 and package gates
pass. Focused16 passes at `controls-db28cb90b6a846c3973277ff04943a9d`;
78 identities,1248 final hashes and76 unchanged proof hashes in four paired
cases reconcile, with genuine records retained. All413 full controls pass at
`controls-93cd462c467642f78cd232b29a30fbfeb`:71 equivalent and342 incorrect.
All78 identities,32214 final hashes and627 unchanged proof hashes in33
paired cases reconcile; genuine full records are retained byte-for-byte.
That own47c1612/413 snapshot is superseded above. Actual source/progress/array-containment/capacity
and fixed1332/592 sufficiency joins remain open.

## Accepted canonical subtable-width coverage

`subtable_coverage.rs` describes root prefixes as blocks of the normalized
canonical space, using source codes and mathematical division, not a builder
or proof helper. Its source context retains original lengths/histogram,
current remaining population, canonical bucket position and maximum length.
`proofs\subtable_coverage.rs` connects the lookahead boundary to canonical
intervals, proves same-root width coverage and no canonical-root revisit,
then bridges normalized prefixes to the actual reversed wire keys.
Wire keys are not numerically monotone; the independent eight-symbol fixture
pins0,2,1,3. A complete six-symbol fixture pins a first-filled depth and
excludes a longer symbol in another root.

The actual native width function adds conditional original-source coverage
while preserving every original input, numeric result and executable step.
Source/current-population and canonical-cursor premises remain caller joins.
General page ownership, constructor storage/capacity outcomes and public
decoding are not proved by this step.

Fresh600/0 at own08d4 has76 inputs and104 production/139 proof bindings.
Native/extracted143 and established package gates pass. All403 controls/
459 anchors/33 paired cases preflight. Preceding a4e4 focused20 aborted when
a computed fixture's false model expression was rejected during preprocessing;
no aggregate is accepted. The repaired fixture computes independent scalar
inputs, preserving every model expectation and contract. Exact root-scale
challenge now rejects cleanly594/6 with76 own identities/final hashes audited.
All20 repaired focused controls pass at
`controls-f08765da7563486d8e40add8cbb151c6`: five equivalent600/0,
eight incorrect599/1, three598/2, two597/3 and one each595/5,594/6.
All76 own identities,1520 final hashes and72 unchanged independent proof
hashes in four paired cases reconcile; genuine records are retained.
All403 full controls pass at
`controls-23fec8d052634ab6983871473a0d5bfa`:68 equivalent and335 incorrect.
All76 own identities,30628 final hashes and594 unchanged independent proof
hashes in33 paired cases reconcile; genuine full records are retained.
That own08d4600/403 snapshot is superseded by page ownership above.

## Accepted canonical child-emission bridge

`table_emission::child_context` relates the original source lengths and
histogram to one contained child link, its root prefix and the mathematical
canonical child prefix. It does not read a producer or proof helper.
`proofs\child_emission.rs` proves exact root/tail splitting, bounded child
prefixes, full `u64` cache projection and replica/source-prefix equivalence.
The actual native emitter's complete result then yields the matching
canonical leaf or the original selected cell on a nonmatching source prefix.
Its executable algorithm, preconditions and original full matrix frame are
preserved.

Independent three-symbol contexts pin both children, wrong-root rejection
and high cached bits; an independent emitted-child witness establishes
non-vacuity. The source histogram/prefix, same-root and contained-link premises
remain caller obligations. General allocation/page ownership, processed-prefix
progress, capacity/error outcomes and public input availability are not proved
by this per-child step.

Fresh577/0 at own0d47 has74 inputs and104 production/128 proof bindings.
Native/extracted143 and established package gates pass. All390 controls/
439 anchors/31 paired cases preflight. All16 focused controls pass at
`controls-e27d3bf3ec3248d184250af6f2755dbd`: four equivalent577/0,
five incorrect576/1, five575/2 and two574/3. All74 own identities,1184
final input hashes and34 unchanged independent proof hashes in two paired
actual emitter/model cases reconcile. Genuine primary records are retained
under `verus\evidence\2026-11-12-child-emission-*`.
All390 full controls pass at
`controls-c7379bff5f0f45bdafb6b7a1a8d999f7`:65 equivalent and325 incorrect.
All74 own identities,28860 final input hashes and527 unchanged independent
proof hashes in31 paired cases reconcile. Genuine full result/source records
are retained byte-for-byte. That child-emission snapshot was own0d47577/390;
the width-coverage continuation above supersedes it.

## Accepted linked-table semantics

`linked_table.rs` describes an implementation representation of RFC1951
canonical prefixes, not an executing-constructor replay. Semantic dependencies
are source-prefix matching, independent alphabet metadata, mathematical
root/child indexing and the existing one-bit invalid-hole convention.
`leaf` requires a unique source symbol and exact remaining width after the
root bits; `region` bounds link width, absolute base and complete extent;
`table` selects the canonical leaf for every raw `u64` cache.
The model does not read a producer, allocator or proof helper.

The checked direct-root corollary preserves the existing predicate unchanged.
The independent cumulative-consumption theorem prevents treating child bits
as the complete source length. Empty and full three-symbol two-level fixtures
establish non-vacuity; link fixtures pin exact offsets and containment.
The real native index kernel conditionally derives selected-leaf meaning
under this same table/link relationship, without an availability premise.
General constructor production, allocation/disjointness/progress/partial-error
frames, fixed-limit sufficiency and public state premises remain open.

Fresh567/0 at owndab6 has73 inputs and104 production/121 proof bindings.
Native/extracted143 and established package gates pass. All380 controls/
429 anchors/31 paired cases preflight. All14 focused controls pass at
`controls-7cae3758ecbd4cce860272419571ed30`: four equivalent567/0,
five incorrect566/1, three565/2, one563/4 and one561/6.
All73 own identities,1022 final input hashes and64 unchanged independent proof
hashes in four paired allocation/index cases reconcile. Genuine primary
records are retained under `verus\evidence\2026-11-12-linked-table-*`.
All380 full controls pass at `controls-97506f93257b4b27948b10bc6cb1455f`:
63 equivalent and317 incorrect. All73 own identities,27740 final input
hashes and496 unchanged independent proof hashes in31 paired cases reconcile;
genuine full result/source records are retained byte-for-byte.
That linked-table snapshot was owndab6567/380; the child-emission continuation
above supersedes it.

## Accepted fixed-literal source semantics

`reverse_nine` is an explicit bit permutation. `literal_symbol` selects a
source symbol from the four independent canonical ranges after reversing the
nine-bit root word; it is not an executable-builder replay.
`literal_entry` combines that symbol's RFC width with the already independent
length metadata, exact EOB96, reserved64 or direct literal value.
Its dependencies are source ranges, bit/integer arithmetic and Huffman
metadata, not a production table, producer or proof helper.

`nine_bit_prefix` and `literal_selected_prefix` prove generic canonical-prefix
agreement. `literal_table` derives canonical table meaning and uniqueness
using the checked general prefix theorem. Eleven named independent cells
pin range endpoints, EOB replication, largest length and reserved classes.
The actual native source retains each original cell once in32 finite const
producers, with checked exact model-slice contracts. The real flattening loop,
exec const and native-used getter complete the source join.

Fresh550/0 at own6aa5 has71 inputs and104 production/111 proof bindings.
Each native block checks sixteen independent model cells before sequence
extensionality; only ghost proofs changed. Native143 and format/diff checks
pass again; preceding extracted143 and established package gates concern
unchanged executable code. On preceding70ac all18 focused controls pass at
`controls-b9957992a6754df0b487db911511d5b1`: four equivalent550/0,
eight incorrect549/1, two548/2, one546/4, two544/6 and one516/34.
All71 own identities,1278 final hashes and30 unchanged independent proof hashes
in two paired cases reconcile. Its full370 replay at
`controls-23e2e0a52a204f69a83a25f652e961c3` aborted on resource contamination
in block448 under the wrong-first-width mutation; no full aggregate is accepted.
Current6aa5 rejects that exact challenge cleanly514/36. All29 expanded focused
controls pass at `controls-e0a7cefaa3444ba0941078f89f5fd10f`: five equivalent,
24 incorrect. All71 own identities,2059 final input hashes and30 unchanged
independent proof hashes in two paired cases reconcile. Genuine current
records are retained under `verus\evidence\2026-11-12-fixed-literal-source-*`,
with preceding70ac records preserved as `before-cellwise`.
All370 full controls pass at `controls-78acc1bb9a06437f96465e4265536c8c`:
61 equivalent and309 incorrect. All71 own identities,26270 final input
hashes and465 unchanged independent proof hashes in31 paired cases reconcile;
genuine full result/source records are retained byte-for-byte.
That continuation's qualified source is own6aa5550/370, superseded above.
The abandoned monolithic proof's resource-contaminated
negative control and subsequent subrange/macro/stack failures are retained,
not passing evidence. No resource limits or normative domains were changed.
Public decoder, extra-field, availability, history and callback/fast paths
remain separate.

## Accepted fixed-distance source semantics

`fixed_trees::distance_entry` composes an explicit five-bit reversal with the
independent Huffman distance base/extra arithmetic. Symbols30/31 have bits5,
value0 and the pinned static invalid opcode64. The opcode pin is stricter
than generic invalid semantics, which intentionally permits multiple invalid
encodings. It depends on source widths, bit arithmetic and RFC metadata,
not the actual table, its producer or a proof helper.

`five_bit_reversal`, `distance_prefix` and `distance_table` connect that model
to the generic canonical relation. `independent_distance_cells` fixes five
boundary/reserved cells independently of the executing producer. The actual
literal array is preserved in a native const producer, checked cell-by-cell
against the model through a ghost sequence snapshot. The actual field
constructor, exec const contract and getter are checked, not assumed.
Both normal fixed-distance selections use the getter; their public caller
proofs and callback/fast paths remain open; the literal source join is
established separately above.

Fresh504/0 at owna313 has71 inputs and70 production/107 proof bindings.
Native/extracted143 and established package gates pass. Corrected focused14
passes at `controls-de7ea0382e0e4b3381e67e09f33e75e6`, with71 own identities,
994 final hashes and30 unchanged proof hashes in two paired cases audited.
Full352 passes at `controls-98a52c1b12c54b62941781310ccec176`, with24992 final
own-source hashes and435 unchanged proof hashes in29 paired cases audited.
That continuation's qualified source is owna313504/352, superseded above.
Failed const-mode/array-interpreter development
and the first equivalent-control rejection are retained, not passing evidence.
Concrete false compute expressions in the next focused run produced no
formal summary. The independent expected cells now use ghost locals, keeping
the same requirements while making false comparisons ordinary SMT failures.

## Accepted fixed-tree source assignment

`fixed_trees.rs` freezes RFC1951 3.2.6 literal ranges0..143=>8,
144..255=>9,256..279=>7,280..287=>8 and32 distance lengths of5.
`literal_code` records the resulting canonical integer assignment by source
symbol, not a root-table index or reversed wire word. Its semantic
dependencies are mathematical sequences and piecewise integer arithmetic;
it reads no production table or proof helper.

`proofs\fixed_trees.rs` independently derives prefix counts from those ranges
and connects them to the existing generic canonical-code model. It proves
starts7=0,8=48,9=400, every literal/distance assignment, fixed full histograms,
code-space completeness and accepted maximum widths9/5. Named fixtures fix
range endpoints. These supporting population/slot relations are internal,
not new requirements. These foundation results alone do not prove actual
static arrays/getters or reversed placement; see the accepted source joins
above. Fresh492/0 at own669f; all11 focused controls pass with
70 own identities/770 final hashes audited. Full338 passes at
`controls-8ac4257c192d42a49eae47d5810cac97`;23660 final own-source hashes
and405 unchanged proof hashes in27 paired cases reconcile. Latest fully
qualified source is own669f at492/338.

## Accepted native root-word projection

`root_table_proofs::word_entry` connects a canonical table to the original
raw word, not just its finite root index. It uses the checked low-root
projection of every canonical prefix, preserving both the unique leaf and
the no-matching-symbol invalid-hole case. `lookup_root_entry` executes the
same mask/index operation for root1..15; its exact selected-cell guarantee is
unconditional under physical bounds, while canonical meaning is conditional
on `root_table::table`. The CodeLengths wrapper preserves the original
stronger contract. Normal native literal/distance root probes share this
kernel, but their public caller premises remain unproved.

The table relation is not silently strengthened to prove speculative
byte-equality: reserved-invalid encodings are intentionally nonunique, and
accepted/incomplete shape information belongs to constructor results.
No availability guarantee follows from a speculative raw lookup.
Fresh481/0 at own c3dd and native/package gates pass. All19 focused controls
pass with1292 final own-source hashes and28 unchanged proof hashes in two
paired cases audited. Full327 passes at
`controls-23a02659af5f4721b992d3f4d244a795`;22236 final own-source hashes
and378 unchanged proof hashes in27 paired cases reconcile. Latest fully
qualified lookup source is preceding c3dd at481/327.

## Accepted all-alphabet root-only semantics

`root_table.rs` adds the canonical constructor audit surface for all three
alphabets: `entry` specifies a unique matching canonical symbol and its
`table_emission::leaf` meaning, or the exact `invalid_hole` with no matching
symbol; `table` applies that relation to every contained root cell.
`result` covers empty/invalid/capacity/success outcomes, sorted workspace and
all unused table/workspace frames. Its transitive semantic dependencies are
canonical Huffman prefixes/length classification/capacity, alphabet-specific
leaf semantics and preparation's documented implementation capacity policy.
It depends on no proof helper or executing table builder.

`seen`, `written` and opaque `progress` are internal induction relations over
processed sorted positions, not additional normative output definitions.
The actual loop uses them to derive complete canonical tables and the
accepted one-bit incomplete case. The latter has a sole prefix0 symbol and
an invalid prefix1 hole. An independent distance0 fixture fixes both entries
without calling the constructor. The original exact CodeLengths replay
contract is recovered by a separate checked semantic-to-replay bridge.

Fresh478/0 at `acceptance-ee258ca466014caaa47ac668539e8894` and native/extracted143
pass. Focused16 and seven inherited loop controls pass; the own-source audits
reconcile1088+476 final hashes and98 unchanged proof hashes in seven paired
cases. The paired actual/model hole-opcode mutation rejects solely the fixed
independent distance fixture. Full322 qualification passes at
`controls-294a6ba3acfa4adc86581539f53874a6`; all68 own identities,
21896 final hashes and378 unchanged proof hashes in27 paired cases
reconcile. Latest fully qualified snapshot is own ee25 at478/322. Domain: at most
19/288/32 symbols, lengths<=15, requested root>=maximum, supplied full-root
storage and sufficient accepted-input workspace. This is not a public-parser
theorem or permission for wire code-length alphabets above seven bits.
Subtables, static fixed tables and whole-library correctness remain open.

## Accepted actual entry emission

`table_emission.rs` specifies alphabet-aware leaf meaning and exact mathematical
replica geometry, including the complete outside-cell frame and returned
prior-region size. The native-used helper composes the actual entry maker and
replicator; it does not duplicate their algorithms. Its full model remains
checked for every valid contained region, while explicit scalar/root-region
projections keep unnecessary general-region quantifiers out of the existing
root-only caller. Opacity changes proof unfolding, not the contract.

Independent proofs separate leaf roles from table links, EOB and reserved
invalid operations. A nonzero-base, unequal-width fixture preserves the root
link and pins both identical leaf entries selected by different speculative
completions. This is entry agreement, not a proof of extra-bit values,
availability, canonical construction or complete decoding.
An actual constructor-input witness reaches the same nonzero-base geometry
using a complete twenty-six-symbol literal tree, including EOB; it also checks
both root links and untouched table/work suffixes. It is not a public-stream
witness. Fresh463/0 at own frozen `2c1ef82382f14b4d9bab6c60a53131cb`,
native/extracted140 and all established package gates pass.
The real loop metric is now opaque at callers, with its
unchanged subtraction explicitly revealed in the checked decrease lemma;
this avoids resource-contaminated constant-metric controls without changing
the loop's actual ranking expression. On preceding9241, all25 focused controls
pass: four
equivalent461/0 and twenty-one incorrect460/1, audited against66 own identities,
1650 final hashes and39 unchanged proof hashes in three paired cases.
Its full311 replay aborted on the paired clamp mutation: the intended
independent boundary failed, but the parent constructor also exhausted resources.
The unchanged clamp model is now opaque, explicitly revealed in its scalar
producer and boundary proof; a checked upper-bound lemma exposes the case used
by the actual root-only caller. All eight targeted controls pass on d109:
two equivalent462/0 and six incorrect461/1, with66 own identities/528 final
hashes and26 unchanged proof hashes in two paired cases audited.
That source's focused41 aborted on an equivalent paired literal-capacity edit
with constructor resource exhaustion. The unchanged capacity-policy model is now
also opaque; its scalar producer and independent policy fixture reveal it.
A checked universal CodeLengths-capacity lemma supplies the actual constructor,
without exposing the other alphabets' thresholds. All41 focused controls pass
on2c1e: six equivalent463/0, thirty-five incorrect462/1,66 own identities/
2706 final hashes and78 unchanged proof hashes in six paired cases.
The coupled clamp/capacity/base mutations reject only unchanged independent
fixtures. All311 full controls pass at `controls-4232d1134e134781b57d43207a69c30f`;
66 own identities/20526 final hashes and325 unchanged proof hashes in25 paired
cases reconcile. Latest fully qualified is own-source463/311 at2c1e.

## General constructor preparation

`table_preparation.rs` specifies exact empty/invalid/capacity/ready outcomes
independently of executable helpers. It uses the canonical histogram,
classification and bucket ordering, integer clamping, fixed baseline capacity
policy 1332/592, and RFC-grounded selector metadata. Capacity rejection occurs
after sorting: the entire table and workspace suffix are preserved, not the
old workspace prefix. Empty/invalid input preserves all workspace; empty input
changes only the first two table cells to the prescribed invalid entries.

The actual native-used producer, scalar clamp/capacity decisions and existing
root-only caller pass fresh454/0 at own frozen
`e08dfd21febf4034834d24dc48e4ef9d`.
All native/package gates pass. The scalar decision covers every `usize` used
count without array premises; extracting it prevents irrelevant array state
from contaminating a false policy control with solver-resource failure.
The scalar clamp similarly separates every requested width and ordered
minimum/maximum bounds from array state. Preparation uses a function-local
isolated prover without resource-limit or contract changes.
Independent policy/clamp boundaries and sixteen new controls supplement
actual refinement. All sixteen focused controls pass on that exact source;
all63 identities/1008 final hashes and36 unchanged proof hashes in three paired
cases reconcile. Coupled clamp/capacity mutations reject only independent
unchanged fixtures. All295 complete controls pass on that exact source, with
all63 identities/18585 final hashes and276 unchanged proof hashes in23 paired
cases reconciled. **454/295 is accepted only at its own `e08d` source.** Ready is
not supplied-buffer containment, a general canonical returned-table theorem,
fixed-capacity sufficiency, or proof of the complete public decoder.

## Trusted foundation and missing joins

### CRC semantics and current induction

`crc32.rs` independently fixes the reflected polynomial to `0xedb88320`.
`times_x` is the reflected bit recurrence from RFC 1952's CRC appendix;
`shift_bits` iterates it. `byte_step` XORs an input octet into the low
byte and takes eight bit steps. `raw_update` inducts over octets, and
`checksum_update` complements the incoming and outgoing checksum.
The initial value and the conventional `123456789` check value `0xcbf43926`
are checked model properties, not substitutes for RFC/model review.

`product_terms` XORs shifted monomials selected by the first operand's bits,
with `0x80000000` representing one. The actual `multmodp` refines that
definition for every operand pair, including zero; its actual public
`crc32_combine_op` caller is also checked. Polynomial exponentiation, the
cyclic exponentiation table, and CRC concatenation are not established.

`..\proofs\crc32.rs` proves mask progress, zero-tail termination, XOR
linearity, shifts without reduction, and the table-based byte recurrence.
The actual generic table builder establishes its cell formula under explicit
dimension/overflow preconditions. The actual byte-loop kernel preserves the
raw-prefix invariant for arbitrary slices and seeds **under a correct-table
precondition**. That precondition is now discharged by the real
`CRC32_BYTE_TABLE` initializer, `get_crc_table`, and `crc32_naive_inner`
producer chain. The outer word/braid paths, complementing public checksum
entry and hardware dispatch remain separate unproved callers.

### Decoder foundations

`bitreader.rs::sync_bytes` describes the whole octets remaining after
discarding the partial least-significant octet of a buffered word. The actual
synchronization drain refines it for any word with a count at most 32, including
nonzero discarded bits. It proves exact output bytes and final word/count,
array bounds and termination. Establishing that count bound at the real
pointer-based bit-reader caller is outstanding.

`word_bit` and `buffered_bits` independently describe the available word
as a least-significant-first Boolean sequence. Actual peek, consume and
byte alignment refine this representation with complete word/count results.
Requested width/shift bounds are explicit, and the consumed count may be 64
without requiring a shift by 64. Peeking does not assume availability.
High cached bits may be nonzero even with count zero; the representation
does not impose a false canonical-zero-above-count invariant.
`peek_root_index` relates the actual 64-bit mask result to the canonical
model's low-32-bit root remainder. The actual table lookup composes both
proved kernels; real parser/reader state and memory obligations remain open.

`root_entry_bounds` derives every active entry's positive code-bit count,
bounded by the root, from the canonical returned-table meaning.
`constructed_root_bounds` connects those bounds to the complete constructor
result, handling the empty-tree invalid entries separately rather than
assuming every successful result represents a nonempty complete tree.
Actual `inftrees::read_code_length` composes lookup and real slice input.
`code_length_source_prefix` independently interprets the original source
using the low-first numeral and canonical MSB-first Huffman code, without
reading a table or observed output. `available_source_prefix` proves its
equivalence to numeric register matching for available code bits.
`root_entry_source` transfers selected-entry meaning to the actual source;
`root_source_ready` shows that an exhausted buffer has a complete source
code exactly when its selected entry is available. The actual reader now
exports source meaning on `Some` and absence of any full source code on
`None`, conditionally on the nonempty canonical table relationship.
The independent RFC 1951 3.2.2 example pins all eight numeric codes and B's
nonpalindromic 011 wire prefix. Its numeral, reversal, canonical-assignment
and source-readiness definitions are all part of the audit surface.
This does not assign canonical meaning to the successful empty-tree invalid
table outcome or replace the retained-alphabet/caller obligation.

It returns an already available code without prefetch, or reads exactly one
byte when needed and supplied; an empty exhausted input leaves all registers
unchanged. Its full contract fixes readiness, selected entry and conditional
canonical meaning, byte accounting, all raw bits, cache and unread stream,
without consuming the selected code. The semantic dependencies are the
existing root-table/canonical-prefix definitions and bit/input views.
The native `CodeLens` loop uses this same body through the new symbol-step
caller. Header-snapshot lifetime and native/public caller premises remain
separate obligations.
The actual reader additionally proves minimal byte advancement for the selected
code width under the canonical table relationship, and unconditionally for
root 1 (including empty-tree invalid entries). A filled-word low-prefix
projection and inverse completion-stability argument establish this from the
actual producer, not an assumed decoded width. Count zero uses modulus 1.

`repeat_extra_width` fixes RFC 1951 3.2.7's two/three/seven-bit repeat
fields; `repeat_extra_value` uses the independent binary numeral on the
source immediately after the selected code. `repeat_extra_bounds` relates
these fields to the independently fixed 4/8/128 exclusive limits.
The value definition is verifier-opaque and revealed selectively at the
actual numeric bridge and independent fixtures. Its unchanged sequence/numeral
definition remains part of this semantic audit, not a trusted opaque oracle.
A fixed ten-Boolean fixture independently expects 1/5/101 after three code
bits. `repeat_consumed_bits` separately models baseline `5dbef50`'s
`Mode::CodeLens` partial-commit policy, not an RFC error-code rule:
truncation consumes no code/extra bits; repeat 16 without a previous value
consumes only the code, and only after the whole field is available;
success consumes code and extra. Fixed fixture clauses cover those boundary
states. All these definitions and their sequence/numeral dependencies are
part of the semantic audit.
Actual `header_lengths::read_repeat_extra` proves every typed outcome,
exact minimal byte consumption, exact raw partial state, selected numeric
extra value and cache/unread-stream preservation. The real parser uses the
same body through the guarded native adapter before the existing repeat
expansion. The new actual lookup-to-step candidate derives opcode/code-width
provenance under the constructed-table relationship; persistent original
alphabet and public caller establishment remain open.

`repeat_input_transition` combines source-field interpretation with
`repeat_transition`'s independent repeat meaning, allowing suspension only
on insufficient field bits and exact unmodified length/progress frames on
every error. Fixed independent fixtures pin exact-fit expansion, a one-short
overrun, missing previous, truncation and the distinction between completed
error and input suspension. Actual `header_lengths::read_repeat_lengths`
discharges the expansion's extra-value premise using the actual field reader
and preserves its exact raw/cache/whole-stream/accounting frames. The native
repeat branches now call this joined body through the symbol-step dispatcher.
The accepted symbol-step additionally joins actual opcode lookup. The new
loop candidate composes it; pointer provenance remains unproved.

`header_decoding_table` is a table representation relationship, not a normative
parser: exactly nineteen alphabet lengths, their canonical root table or the
successful constructor's two one-bit invalid entries. `constructed_header_table`
derives it from the actual constructor result. `root_entry_symbol` and
`header_entry_symbol` extract exact value/width provenance, without treating
empty entries as canonical codes.
`direct_transition` fixes the sole append and all other array cells.
`symbol_input_effect` composes that result or `repeat_input_transition`
with exact field width, minimum byte accounting and partial bit commits.
`symbol_input_transition` selects a symbol using `code_length_source_prefix`
over the original alphabet/source, independently of any observed table entry.
Its transitive semantic dependencies include canonical assignment, maximum
length, low-first numerals, direct/repeat transitions, `needed_bytes` and the
baseline partial-commit policy. Both new transition definitions are selectively
opaque, not axioms. The empty-alphabet branch explicitly preserves baseline
`5dbef50` behavior: each available bit appends zero, regardless of its value;
the subsequent missing-EOB check remains a separate caller obligation.
Fixed literal fixtures pin the complete two-code alphabet for symbols 0/16
and their direct/repeat/error outcomes, including exact byte/drop counts,
plus nonzero input to the empty-tree alternative. The actual native-used
`read_length_symbol` joins lookup to `read_selected_length_symbol` and the
repeat reader/expander, with complete raw/cache/stream and array/progress frames.
This symbol-step is accepted at its own frozen 400/210 source.

`header_loop.rs` adds the loop's canonical audit surface. `State` binds the
length array/progress, raw word/count, cumulative byte advance and dropped-bit
coordinate. `register_step` requires each actual field's bounded fill and
exact shift over the original pending-input subrange; `register_path` composes
these relations without trying to preload more than a machine word.
`symbol_step` requires that **same register relation** and
`symbol_input_transition` over the original source suffix. `symbol_path`
admits only successful prefix fields; `result` requires completion or the
first suspended/error field after that prefix, with initial source identity.
Its transitive semantic dependencies include every symbol-transition
dependency above, `State`, sequence indexing/paths, `input_bits`,
`buffered_bits`, `filled_word`, machine shifts and byte/bit accounting.
No canonical definition depends on the new proof helpers.

The actual native-used loop maintains those ghost paths and one quantified
original alphabet through the immutable table relationship; no scratch-array
overwrite replaces that alphabet. Separate raw and semantic witnesses alone
would be too weak: every modeled symbol edge also fixes its raw transition.
Independent literal fixtures cover complete direct/repeat output and partial
prefixes on suspension/overrun. `empty_path_zero` and
`empty_result_missing_eob` prove the empty-tree missing-EOB property, not the
public API mode/error-message join. The actual loop is accepted at its own
frozen 419/221 source: native gates, sixteen focused and all 221 complete
controls pass; all 54 input and 11,934 final case-input identities reconcile,
with independent proof inputs unchanged in all ten paired controls.
The actual EOB caller is accepted at its own frozen 427/233 source: sixteen
focused and all 233 complete controls pass. All 54 input and 12,582 final
case-input identities reconcile, with independent proofs unchanged in all
twelve paired controls.
`header_result` maps the four shared `HeaderOutcome` representation tags to
the independent loop result plus EOB index 256 only on completion. Its semantic
dependencies are `result` and that shared enum, array indexing, and zero/nonzero
EOB; it does not call an executable checker or proof helper. Independent
zero-step complete fixtures pin zero/nonzero EOB, and stopped-field fixtures pin
suspension versus invalid repeat despite a zero EOB slot.
`empty_header_rejected` derives the actual caller's empty-alphabet rejection
from `empty_result_missing_eob`. The native-used message selector is verified
against exact baseline strings, also pinned by the C-reference public fixtures.
Native cross-call pointer/cache/alphabet and complete public mode/exit joins
remain open.
The focused paired EOB control changes the actual checker, local contracts and
`header_result` together to accept zero EOB/reject one. Its actual refinement
stays aligned; the unchanged independent empty-alphabet rejection theorem and
completed-EOB fixture reject the coupled defect.

`header_producer.rs` adds the accepted 435/246 constructor/caller continuation.
`alphabet_result` interprets the actual three-bit fields, omitted-field padding,
minimal byte advance, complete raw fill/shift/cache state and
`huffman::code_length_result`. `constructed_result` uses that **same intermediate
state** for the produced alphabet, table/work result, buffered/unread source and
the decoded-header result, translating global advances/drops into the loop's
local coordinates. `result` distinguishes alphabet suspension, invalid
construction and constructed decoded-header outcomes.
`decoder_start` names the zero decoded progress and local byte/drop coordinates
at the constructed-table boundary; the actual caller checks this boundary
immediately, before invoking the decoder.
The semantic dependency closure includes `header_loop::State/header_result`,
the shared `HeaderReadOutcome`/`InflateTable` data representations,
`dynamic_header::length_header/prefix_fits`, `huffman::code_length_result`,
`bitreader::needed_bytes/buffered_bits/filled_word/cached_suffix`, sequences,
array indexing, shifts and byte/bit arithmetic. No model calls proof helpers or
executing code. The actual caller supplies the real producer and constructor,
not an assumed table relationship. Its independent fixture pins twelve buffered
zero alphabet bits, a 128-entry empty fallback table with untouched suffix,
workspace preservation, root/used metadata and suspended zero decoded progress.
Native gates and all seventeen focused controls pass on the fresh `cbb6`
434/0 source. All 57 own identities and 969 final case-input hashes reconcile;
independent proofs remain unchanged in all six paired controls.
Explicit raw-fill witnesses and immediate reset/byte-result bridges repair
trigger sensitivity and resource contamination without weakening semantics.
The coupled executable/model reset defect rejects solely in the independent
fixture. Aborted replays are not accepted evidence. Complete 245-control
qualification aborted on an older constructor-result mutation's resource
contamination. A local canonical zero-index entry/opcode proof now verifies
at 434/0 on `ad1a`; native gates and all eighteen focused controls pass.
All 57 own identities and 1,026 final case-input hashes reconcile; all six
paired cases retain unchanged independent proofs. The next complete replay
aborted on resource contamination in the constructor's termination mutation.
The identical ranking is now named internally with a separately checked
arithmetic descent step, whose premises the actual loop discharges.
Fresh `3602` acceptance passes 435/0 and native gates pass; all twenty focused
controls pass. All 57 own identities and 1,140 final case-input hashes reconcile;
independent proofs remain unchanged in all six paired cases. All 246 complete
controls pass; all 57 own live/acceptance/frozen/baseline identities and 14,022
final case-input hashes reconcile. All ten proof inputs remain unchanged in
each of the fourteen paired multi-file cases. This accepts the constructor join
at its own frozen source, not the public/count/profile/cross-call theorem.
Public/cross-call premises above remain separate.

`dynamic_start.rs` adds the accepted 441/258 count/profile/header join.
`counts_result` interprets all fourteen raw count bits, minimal byte advance,
the exact loaded/shifted word and count, unread stream and unchanged storage.
`compatibility_profile` separately names the baseline <=286/<=30 policy; it
does not narrow the raw RFC HDIST interpretation or resolve its policy gap.
`composed_result` shares one actual post-count state with the alphabet/header
producer, resets progress only after profile acceptance, and translates global
byte/drop coordinates to that caller's local coordinates. The typed result
distinguishes count suspension, profile error and parsed-count/header outcomes.
The semantic closure is the preceding alphabet/header model, count-field
interpretation, bit-register/sequence semantics and shared data representations.
No definition calls executing code or proof helpers. The independent bounded
13/14-bit fixture pins no reset versus reset/alphabet suspension and storage
frames; fixed compatibility-boundary properties challenge a paired profile
mutation. Native gates and all twenty focused controls pass; all 60 own source
identities and 1,200 final case-input hashes reconcile. All eleven independent
proof inputs remain unchanged in each of eight paired cases. The coupled
profile mutation fails only the fixed compatibility-boundary obligation, not
the aligned actual refinement. All 258 complete controls pass; all 60 own source
identities and 15,480 final case-input hashes reconcile. All eleven independent
proof inputs remain unchanged in each of sixteen paired cases. Acceptance
binds the frozen `c4b2` source. The public mode machine, pointer and cross-call
obligations remain open.

`huffman.rs::{subtable_link,subtable_index,subtable_link_result}` adds a
table-representation relation for the accepted actual allocation/link join.
These definitions depend only on `Code`, sequences, arithmetic and mathematical
capacity, not executable or proof helpers. The link encodes the absolute start
of the same adjacent region supplied by the actual width/allocation producer.
The result relation pins that start to the old used count, writes precisely
one root cell on success and preserves the entire table on capacity rejection.
The universal mathematical index theorem gives `[next, used)` bounds; a
sixteen-cell fixed fixture distinguishes prior-subtable offsets, index wrap
and rejected writes. This is not yet a proof of native second-level lookup,
root-prefix/canonical leaf meaning, or general caller/full-buffer containment.
Fresh `7049` acceptance passes 445/0 and all native/package gates pass; 269
names/294 anchors preflight uniquely and all twenty-one focused controls pass.
All 60 own source identities and 1,260 final case-input hashes reconcile;
all eleven independent proof inputs remain unchanged in each of four paired
cases. A coupled offset defect rejects only the independent index-bound and
fixed-fixture proofs. All 269 complete controls pass; all 60 own source identities
and 16,140 final case-input hashes reconcile, with all eleven independent proof
inputs unchanged in each of eighteen paired cases. This accepts 445/269
at its own frozen `7049` source, not general canonical constructor semantics.

The candidate actual `lookup_subtable_index` now refines this independent
mathematical index for every raw `u64` word under positive link widths totaling
at most fifteen. `huffman_lookahead::masked_subtable_index` proves the combined
low mask/right shift equals quotient/remainder selection; its proof uses
bit-vector arithmetic and checked vstd power/shift/mask properties, not another
executable selector. The suffix bound precedes the machine cast and addition.
An independent fixture pins unequal widths, high cached bits and a full-offset
endpoint beyond `u16` result range. Any same allocator-produced link derives
conditional region bounds for the actual result. Both slow distance consumers
use the kernel without changing refill/readiness/drop/error order; no available-
bit premise is assumed. Literal/length and fast-loop selectors, native table
reads, canonical leaf meaning and general/public callers remain separate.
Preceding `f44e` acceptance passes 449/0 and all native/package gates pass.
All 60 own input identities reconcile; 279 names/308 anchors preflight uniquely
and all twenty-three focused controls pass. All 60 own source identities and
1,380 final case-input hashes reconcile, with all eleven independent proof
inputs unchanged in each of four paired cases. The coupled code/model/local-
contract missing-base mutation fails only the independent link-bound and two
fixed-fixture proofs. The first complete 279-control replay aborted on resource-
contaminated omission of the actual alphabet constructor and is not accepted.
Local post-constructor progress/padding/result checkpoints and a function-local
isolated prover decompose the unchanged contract without execution/domain/
contract/limit changes. Fresh `ca8d` acceptance passes 449/0 with all native/
package gates. The original omission rejects 448/1 without contamination;
all 60 own identities and 60 case-input hashes reconcile. All twenty-nine
expanded focused controls pass; all 60 own identities and 1,740 final case-input
hashes reconcile, with all eleven independent proof inputs unchanged in each
of four paired cases. All 279 complete controls pass; all 60 own identities
and 16,740 final case-input hashes reconcile, with all eleven independent proof
inputs unchanged in each of twenty paired cases. This accepts 449/279
at its own frozen `ca8d` source, not a general-constructor theorem.

`append_compatible` states when OR-ing an input word appends the intended
available bits despite existing cached ones. `cached_suffix` gives a stronger
pending-input invariant: every set bit above the available count agrees with
the unread low-first input, and no such bit exists beyond that input.
Zero bits need not have been read. Its opaque boundary is revealed only in
the preservation proofs, not assumed as an axiom. `read_agrees` similarly
describes the incoming word's set bits; byte/full-word prefix identity supplies
it. Actual consume/alignment preserve the cache invariant, and actual append/
refill derive compatibility and retain the correct pending suffix. This is
register/input-model composition, not verification of the unsafe input read.
Actual unused-byte register extraction retains exactly the partial octet and
clears the cache for every possible pending input; the native pointer rewind
must still be connected to the returned byte count.

An unpromoted reader-cache proposal proves preservation through arbitrary
finite actual header register paths, conditional on initial cleanliness.
Its six lemmas have their own820/0 acceptance and four-control source audit.
The subsequent isolated extension uses that induction on every actual
`read_length_symbols` exit and exports compatibility with arbitrary replacement
pending input; `read_length_header` consumes it to export a clean final cache.
These are conditional postconditions, not strengthened preconditions or a
claim that native State/pointer adapters establish the initial premise.
Fresh unrestricted extension acceptance passes820/0 at719e after a checked
count-cast normalization fixes an equivalent-export trigger instantiation;
all ten focused controls pass atc7e2. Its96 source identities/960 final case
hashes and56 unchanged independent proof hashes in two paired cases reconcile.
The96 live/accepted/archive hashes match; genuine records are retained
hash-identically. Earlier proposal evidence qualifies only its own snapshot.
Neither proposal was part of canonical814/0 acceptance. Following completed
814/586 constructor qualification, the six lemmas and actual header exports
are now integrated in canonical5d1e820/0, with96 source inputs and unchanged
preconditions/models/executable bodies. All36 focused promotion controls and
the96-input/3456-case-hash/112-unchanged-proof-hash audit in four pairs pass.
Genuine records are retained hash-identically;95 non-control-harness inputs
match isolated719e, preserving later canonical diagnostic fixes.
Full594 completes139 equivalents/455 intended rejections, with96 identities/
57024 final case hashes/1260 unchanged proof hashes in45 pairs audited and
genuine records retained hash-identically. Native State/pointer joins remain open.
Earlier isolated evidence still qualifies only its own snapshot.

The subsequent ordinary bounded-fill extension invokes `exact_fill_clean`
inside actual `buffer::fill_from_slice` on success and input exhaustion.
Its new postcondition is conditional on initial cleanliness and does not
narrow any existing precondition or assume the native pointer/State invariant.
Function-focused2/0 is development-only; fresh dde3820/0/native gates pass,
and all twelve affected controls pass:4 equivalent820/0,7 incorrect819/1,
1 incorrect818/2.96 identities/1152 final hashes reconcile and three genuine
records are retained hash-identically, with no paired case selected. Full820/594
at5d1e qualifies only its earlier frozen source, not this extension.

`input_bits` interprets actual input octets using RFC 1951 3.1.1's low-first
order. `needed_bytes` is the minimum additional whole-octet count required to
reach a target, and `filled_word` specifies every OR-updated register bit.
The actual `fill_from_slice` loop composes this model with actual append,
proving minimal input consumption, exact success/exhaustion and complete
partially committed state, rather than only a successful-return implication.
`filled_word_composes` connects two bounded fills to one ordered concatenated
fill for every raw bit, without requiring zero upper cache bits, including
empty fills/count 64. `needed_bytes_after_prefix` and
`capped_fill_after_prefix` establish remaining/capped minimum-byte accounting
under explicit bounds on the prefix advance. These are proof bridges over the
unchanged models; the accepted actual symbol-step establishes their premises.
The capacity premise allows a full 64-bit buffer when byte alignment permits
it; it does not pretend that every starting count can safely satisfy every
target up to 64. `input_byte_step` and a manually derived two-octet fixture
are requirement-facing bindings. The pointer-based `need_bits` now invokes
this same body, but the unsafe slice/advance adapter and actual parser
invariants remain unverified.

The actual safe eight-octet `read_word` loader proves the same input-bit
identity for all 64 result bits. `refill_from_slice` composes that producer
with actual bulk refill, preserving exact raw registers, byte accounting,
cached suffix and the whole unread stream. A raw-word witness is constrained
by all 64 input bits and exact OR/shift, rather than supplied as an oracle.
The verifier's unsupported `u64::from_le_bytes` is not given an assumed
contract; native and proof builds share the explicit checked octet packer.
The native adapter still constructs an unsafe eight-byte slice, and pointer
validity/provenance and real-reader cache/input identity remain open.

`three_bit_value` interprets a three-bit non-Huffman field arithmetically
as weights 1, 2 and 4; `three_bit_word` connects it to actual peek. Actual
`header_lengths::read_length` joins slice filling, that value, the independent
wire permutation and actual consumption. Its postconditions cover exact
input exhaustion, partial commits, storage/progress frames and whole unread
stream conservation. An existential loaded-word witness is constrained by
`filled_word` for all 64 bits and the exact shift, not an arbitrary supplied
result. `filled_word_empty` proves uniqueness of its unchanged word when
no byte is read; the field contract exports the exact zero-advance raw state.

`header_lengths::read_lengths` now composes the actual complete header-input
loop. `header_fill_bounds` establishes that at most 57 required field bits
fit in 64 after whole-octet rounding for every initial count. `input_suffix`
connects the actual pending input subslice to its bit suffix. The loop uses
the actual field kernel to establish every wire value, unchanged earlier
fields/unwritten slots/tail, minimal byte advance, complete or partial
progress, full raw registers, cached input and whole unread-stream
conservation. Bounded preloading crosses no header syntax-error check;
the complete and exhausted return states retain the original behavior.
`Mode::LenLens` calls this executable chain through its native pointer
adapter.

`low_first_value` independently defines a Boolean sequence's binary numeral
as its first digit plus twice the numeral of the remaining digits.
`buffered_value` proves its equivalence to a masked machine word by induction;
`numeric_field` transfers that result to the actual buffered/input stream.
`dynamic_header.rs::header_counts` applies it to RFC 1951 3.2.7's successive
5-, 5-, and 4-bit fields, adding 257, 1, and 4. These are **raw wire counts**,
including reserved HLIT encodings 287/288 and HDIST values through 32;
they are not an assertion that all encodings are admissible.
Its semantic dependencies are `low_first_value` and sequence slicing, not
production shifts, masks, constants or parsed outputs. Separate bounds and
a fixed fourteen-Boolean fixture constrain the model.
Actual `header_lengths::read_counts` composes fill/peek/consume, returning
all three counts exactly when fourteen bits are available. Both outcomes
cover minimal byte consumption, exact partial/raw state, cache and unread
stream. The native `Mode::Table` assigns the tuple only on success and retains
the inherited `nlen > 286 || ndist > 30` rejection. Its HDIST/RFC discrepancy
remains an explicit unresolved compatibility decision, not a narrowed model.
Paired HCLEN-bias mutations change code and model together while leaving
the fixed fixture and range obligations unchanged.

`dynamic_header.rs::length_header` independently maps successive three-bit
source fields to wire positions, preserves the existing prefix and physical
tail, and optionally zeros omitted fields. Its semantic dependencies are
`wire_position`, `three_bit_value` and sequence indexing; it does not depend
on the production loop or a supplied parsed-result bank. `header_from_wire`
and `pad_read_header` connect actual wire updates/padding to this view.
The actual `read_code_length_table` composes input, field reads, padding and
constructor. It exports exact readiness/consumption, complete partial/raw
state and untouched table/workspace on exhaustion, or the exact padded
lengths and complete `code_length_result` when constructed. Every cache,
unread-stream and storage-tail frame is retained. The mathematical input
view uses actual buffered bits and actual remaining octets.

`rfc_wire_order` separately pins all nineteen positions to the literal order
in RFC 1951 3.2.7. Forward/inverse consistency alone permits a jointly wrong
permutation. Paired mutation controls therefore change production `ORDER`
and both modeled directions together while leaving this fixed requirement
untouched. This is a fixed RFC-derived oracle, not independent human review.

Pointer ownership, parser-established cache/count/header premises, a retained
header snapshot while `CodeLens` overwrites scratch lengths, and the full
streaming theorem remain open. Native adapter regressions provide runtime
boundary evidence, not a pointer/lifetime proof. Detailed findings remain
in local, uncommitted reports.

`huffman.rs::slots` starts with one root prefix and, at each length, doubles
the available prefixes and subtracts the number of assigned symbols.
`valid_prefix` requires all these intermediate spaces to remain nonnegative;
it does not assert that a real decoding table was constructed correctly.
The actual `remaining_code_space` returns `None` exactly for oversubscription,
otherwise the precise final space, for every 16-entry `u16` array.

`occurrences` defines mathematical symbol multiplicity; `minimum_length` and
`maximum_length` characterize the length bounds. The actual histogram loop
refines them for all slices of at most 65535 lengths, each at most 15, ignoring
zero lengths as unassigned symbols. Its caller `analyze_lengths` joins that
producer to the actual code-space checker and classifies empty, invalid, and
accepted inputs. `accepted_lengths` includes the explicit complete-code flag
and one-bit incomplete-code exception; it does not assert that every accepted
internal classification is a complete RFC stream.

The result contract covers each mutually exclusive outcome, so always
refusing valid nonempty lengths does not satisfy it.

RFC 1951 3.2.2 orders symbols first by positive code length, then by original
symbol number; zero-length symbols are unassigned. `valid_histogram` states
exact multiplicities. `before(counts, level)` sums shorter positive-length
buckets, whereas `count_before(lengths, level)` independently counts matching
input symbols. Their proved equality bounds the actual offset loop.
`bucket_entry` requires each bucket ordinal to contain a valid input symbol
with that length and exactly that many earlier equal-length symbols.
`bucket_ordered` covers every ordinal of every nonzero bucket.
`stable_bucket_order` proves strict symbol-number order within a bucket;
`sorted_symbol_position` proves every assigned input symbol occurs at its
prescribed rank. These rules exclude duplicate or omitted symbols.

The actual `sort_symbols` loop refines this model, preserves the workspace
suffix after the nonzero population, and terminates with all indices/additions
in bounds. The actual `analyze_and_sort_lengths` caller discharges its
histogram premise through the existing classifier. It leaves all workspace
unchanged on empty/invalid input and requires sufficient workspace only for
accepted input. The actual parser's length/count/capacity premises and the
general canonical-code/table-fill/decode caller joins remain open.

`canonical_start` follows RFC 1951 3.2.2's first-code recurrence using
unbounded occurrence counts; `canonical_code` adds the earlier equal-length
population. It does not truncate counts to the production histogram type.
`first_code_from_histogram` connects this independent model to a correctly
produced machine histogram. `code_space_partition` relates first codes,
assigned counts and remaining prefixes; `canonical_code_bound` proves that
each assigned code fits its declared bit length. `rfc_canonical_example`
checks all eight numerical codes in the RFC's ABCDEFGH example.

`canonical_interval_contains` describes an assigned symbol's mathematical
most-significant-bit prefix interval
`[canonical_code * 2^(32-length), (canonical_code+1) * 2^(32-length))`.
`..\proofs\canonical_intervals.rs` proves cross-depth bucket separation,
same-length strict rank separation, pairwise interval disjointness and the
32-bit bounds for valid prefix space. Complete-depth induction identifies a
bucket covering any integer in `[0, 2^32)`; quotient/remainder arithmetic and
the exact sorted-workspace relation select an actual assigned symbol in that
bucket. `canonical_intervals_partition` proves existence and uniqueness,
given an exact histogram, bucket-ordered workspace and zero remaining space
at depth fifteen. This complete-tree result does not cover the allowed
incomplete single-distance-code exception.

The actual normalized-code successor adds `2^(32-length)` modulo `2^32`
for every cursor and length 1..15. `word_bit` and `is_reversal` independently
specify the actual five-stage word permutation one bit at a time; the actual
`next_code` caller joins the two kernels. This closes their arithmetic and
bit-order leaves. `normalized_cursor` scales the mathematical canonical code
to its 32-bit left-aligned representation. `normalized_cursor_bound` relates
it to each sorted symbol's independent `canonical_code`, without a machine
histogram truncation premise. `first_code_gap` and `normalized_cursor_next`
prove its next-symbol recurrence, including transitions over empty buckets.
The native RFC fixture checks its entire 16-entry replicated example table;
it is not a proof of arbitrary table construction.

`aligned_cursor` describes a normalized cursor whose unused low bits are
zero. The actual successor preserves this property, and its actual composed
caller returns a reversed code within the declared width. Pure lemmas
preserve alignment when widening the code length and bound a code after
dropping its root prefix.

`table_replica` selects entries in the current table region whose low code
bits match the supplied prefix. The actual replication loop fills exactly
those entries, preserves every other entry in the supplied slice, and
terminates with all arithmetic/accesses checked. Its premises require the
prefix to fit and the entire current region to fit the slice. The root-only
constructor now discharges these premises and entry semantics; the general
subtable constructor does not.
Both roots import the same actual `Code` datatype from `..\zlib-rs\src\code.rs`.

`remaining_count` clips each original bucket by the processed sorted prefix;
`remaining_histogram` describes every mutable count after that prefix.
Population, bucket-location and single-step lemmas derive positive current
counts, usable sorted entries and exact one-symbol updates. The actual
classifier establishes this state at position zero, including the first
nonempty bucket and zero canonical cursor. The actual `advance_symbol`
composes the real successor with the original symbol/count/length update and
preserves the canonical-cursor and remaining-count state. Continuing means
exactly that assigned symbols remain; termination occurs at their exact
population, without a final out-of-bounds workspace read. The real root-only
constructor now joins this state to semantic entries, region dimensions,
replication and exact outcomes. General subtable allocation, root links and
complete table decoding remain open.

`Alphabet` and `symbol_domain` distinguish the code-length alphabet (0..18),
literal/length construction alphabet (0..287), and distance construction
alphabet (0..31). RFC 1951 3.2.5 supplies `length_base`/`length_extra` and
`distance_base`/`distance_extra`: grouped power-of-two formulas, independent
of production lookup constants. The length-258 special case is explicit.
`tables_match` connects these definitions to all actual selected lookup entries.
The distance-table proof inducts across pairs using `distance_base_step`.
The original constants and `CodeType` are shared actual production source.

`entry_meaning` describes direct symbols, literal bytes, end-of-block,
length/distance bases and extra-bit counts, and reserved-symbol invalid flags.
The flag representation is an internal decoder encoding, not an RFC wire
field. The actual `make_entry` proves this meaning and exactly
`length - dropped_root_bits` consumed code bits under explicit selected-table,
symbol-domain and width premises. Actual selector correctness discharges the
table-description premise; the root-only constructor uses this real selector.
The general constructor join remains open.
These results do not prove parsing/validation of subsequent extra-bit values,
reserved-symbol rejection in the decoder, or complete table decoding.
The code-284 extra-bit boundary is also unresolved: RFC 1951 lists 227..257
with five extra bits, whose full base-plus-extra range reaches 258. No fork
reproducer or rejection policy has been established here; the metadata proof
must not be treated as adjudication of that reference question.

`lookahead_space` starts with all cells at the initial candidate width,
subtracts each remaining length population and doubles the available cells
when widening. `chosen_width` requires every earlier candidate to remain
unfilled and the selected candidate either to fill or reach the maximum.
The actual search refines this policy for every 16-entry `u16` array; it does
not assume that counts already describe a valid tree.

The actual `TableLayout` groups the current region start/width and total used
entries. `root_layout` establishes their exact invariant; `advance_layout`
composes the real width search, advances exactly to the old used boundary,
and proves exact new accounting and per-kind capacity decisions. Input
arithmetic/offset premises are explicit, not trusted invariants of arbitrary
callers. Replication derives its region bounds from a valid layout and a
fitting used count. The real outer loop still must connect code prefixes/
widths, alphabet domains, physical table capacity, root links, errors and
coverage outside the restricted root-only domain below. Sufficiency of the
fixed table limits for all parser-valid trees
remains unproved; their exhaustive-search provenance is not an axiom.

`reversed_word` chooses a word satisfying the independent bit-position
relation; reversal uniqueness connects a supplied relation witness to that
choice. `canonical_prefix` applies this relation to the independently defined
normalized canonical code. The independent RFC fixture checks all eight
low-bit prefixes, including the distinction from normal integer bit order.
The model does not read a production decoding table or lookup array.

Opaque `root_codes_after` describes sequential canonical replication in
sorted-symbol order; local zero/step/frame lemmas unfold its recursion.
`root_codes_table` relates every actual cell to that model and requires the
actual sorted workspace. `complete_final_cursor` derives the final wrap to
zero from complete prefix space, rather than assuming an observed cursor.
These results compose in the actual `inflate_table` body, including every
classification outcome, termination, arithmetic/access bounds and unchanged
unused table/workspace suffixes.

This constructor theorem requires the code-length alphabet, at most nineteen
lengths in 0..7, `maximum_length <= bits <= 7`, fitting root table capacity,
and workspace for accepted assigned symbols. Thus subtables are unreachable;
the real parser must still prove these premises. Empty input produces exactly
two invalid sentinels, invalid nonempty input returns without writes, and
accepted input produces the modeled canonical replication and exact root/used
counts. No capacity-error outcome is possible within this domain.
`..\proofs\huffman_decode.rs` now connects that last-writer model to decoding
meaning. An erased width-inductive witness proves bit-reversal existence for
every word; symmetry and the independently stated bit relation prove exact
low/high prefix correspondence. Mask/modulus equivalence and checked
canonical-word alignment relate `code_prefix_matches` to
`canonical_interval_contains`. The interval partition then proves prefix
disjointness and complete coverage.

`root_written_symbol` derives the final matching entry by induction over the
actual sorted workspace. `root_table_decodes` establishes the pointwise
`root_entry_decodes` relation for every used root cell; the actual constructor
now guarantees `root_decoding_table` in its restricted nonempty accepted
domain. Root-width remainder projection proves that every complete `u32`
input word selects the unique matching symbol with the exact code-bit count.
The model does not read an observed table to define the expected symbol.

This is the returned table's lookup meaning, not a proof of the real
bit-reader/parser lookup, input consumption or complete code-length decoding.
General literal/length and distance constructors, the incomplete one-bit
distance exception, subtable links and fixed-limit sufficiency remain
separate obligations.

`dynamic_header.rs` independently expresses the RFC 1951 3.2.7 wire order
with arithmetic and an inverse. `prefix_fits` bounds the already-read
three-bit fields; `padded_header` preserves them, zeros precisely the unread
wire positions and frames every cell beyond the nineteen-symbol alphabet.
The actual write/padding functions and constructor wrapper refine these
models. `code_length_result` factors the constructor's complete outcome
contract without weakening it, additionally retaining workspace length.
Root-entry meaning now explicitly requires symbol membership in 0..18.

`decoded_prefix` bounds the growing combined literal/distance length sequence.
`repeat_count`, `repeat_value` and `repeat_transition` describe repeats
16/17/18 independently of the production fill loop: exact value/count,
capacity or missing-previous rejection, final progress and every storage
cell. The actual repeat kernel composes the actual direct append rather
than assuming a fill contract. The target bound is at most 320 cells,
and opcode/extra-field validity remains an explicit caller premise.
Repeats may copy zero and may cross the literal/distance alphabet boundary.

`huffman_lookahead.rs` derives low-prefix congruence by power factorization
and nested remainders. Once an entry's code-bit count is available, all
`u32` completions sharing those available low bits select that exact entry.
This is a mathematical prerequisite for the actual parser's lazy lookup,
not verification of its reader, input consumption or refill loop.
The full parser must retain a ghost header snapshot when its scratch
`lens` array is overwritten by decoded lengths.

### Trusted foundation

The pinned Verus/vstd, rustc and Z3, and vstd's specifications of primitive
arithmetic, ranges, slices/indexing and `get_unchecked` are trusted. Their
contracts are not proofs of the Rust standard library or compiler. There are
no project-owned axioms, admissions, external bodies, assumed algorithm
contracts, or termination opt-outs in this proof root.

Lifetime and erasure checks remain enabled. This does not qualify excluded
unsafe code, SIMD, allocator callbacks, C pointers, or the FFI interface.
`adler32_fold_copy` and its destination frame are not yet proved. Nor are
SIMD callers' short-kernel preconditions, public dispatch, checksum trailer
encoding/validation, complete CRC producers, DEFLATE, streaming APIs or gzip. See
`..\docs\verification-plan.md` for those independent obligations.
