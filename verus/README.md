# Same-source Verus verification

This isolated, non-publishable package imports **actual production modules**
from `..\zlib-rs\src\adler32`, `..\zlib-rs\src\crc32`, and selected
`..\zlib-rs\src\inflate` and `..\zlib-rs\src\deflate` kernels.
Cargo and Verus use the same executable bodies;
only contracts, ghost snapshots and proof blocks are cfg-erased in normal
Rust builds. The runtime package has no Verus/vstd dependency and its declared
Rust 1.75 MSRV is unchanged. Reproduction requires a repository checkout,
not the published runtime crate alone.

## Pending metadata checkpoint (focused only)

The five actual Pending metadata helpers and three independent byte-segment
lemmas pass focused8/0. Nine focused controls pass:2 equivalent5/0,
6 direct4/1 and1 paired transition-model7/1 rejection. Native44 encoder tests
pass in normal/debug-counter builds, with public reset regressions passing in
debug/release. The registered root now has203 inputs and182 production
bindings, but is not yet a new qualified snapshot: frozen-source acceptance,
selected full-kernel controls and provenance reconciliation remain pending.
Latest qualified evidence is still1144/0 with177 bindings below. Physical
copy/initialization, raw ownership and whole-caller induction remain open.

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
checks enabled. It requires a positive whole-root summary and all 59
expected executable identities plus sixty-five explicit proof/requirement identities,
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
