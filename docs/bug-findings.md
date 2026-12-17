# Bug reports and minimal-fix PR guide

## Scope and provenance

Fifteen numbered findings were recorded during the verified-twin work: **thirteen pre-existing
runtime defects, one runtime regression introduced by the verification changes,
and one regression in the new verification harness**. All fifteen are repaired in
the current verified-twin branch/worktree. This does **not** mean the library has
been fully verified. B12 and B13 are established from the allocation and Rust
reference contracts, with repair regressions; neither has been dynamically
diagnosed by an undefined-behavior detector.

On 2026-11-16, local `main` resolved to
`5dbef501d08c31190bedf07dae5d3d3a29149831`. The first five pre-existing implementations
were checked directly in that commit's Git blobs. Before reproducing B08,
`git diff` against that commit confirmed that the entire actual `deflate.rs`
was unchanged. No remote branch was
fetched, so this is not a statement about the latest upstream or remote `main`.
Before repairing B09, `git diff --exit-code` confirmed the entire actual
`deflate\pending.rs` was identical to that baseline.
Line numbers labeled **main** refer to that exact commit; use the function names
when reporting against another revision.

| ID | Suggested issue title | Severity | Origin / PR target |
|---|---|---|---|
| B01 | `crc32_combine_op` does not terminate for a zero operator | Low, robustness | Issue #583 PR #585· trifectatechfoundation/zlib-rs|
| B02 | `inflateSync` shifts buffered bits in the wrong direction during alignment | Low, correctness | Issue #582 PR #584 · trifectatechfoundation/zlib-rs |
| B03 | Legal primed input violates fast-inflate entry assumptions and rewinds before supplied input | Medium, availability / unsafe boundary | https://github.com/trifectatechfoundation/zlib-rs/security/advisories/GHSA-gfp4-v5g3-fr58 PR #625 · trifectatechfoundation/zlib-rs|
| B04 | `inflateSync` constructs an invalid empty slice for null/zero supplied input | Medium, availability / unsafe boundary | https://github.com/trifectatechfoundation/zlib-rs/security/advisories/GHSA-ph7r-9cmr-9cvc Issue #594 PR #595 · trifectatechfoundation/zlib-rs|
| B05 | Extracted reader adapters abort on legal null/zero-input retries | Medium, verification-work regression | New adapter code, not an independently established main-branch bug |
| B06 | Duplicate control names overwrite verification evidence | Low, assurance infrastructure | New Verus harness, absent from main |
| B07 | `inflateMark` omits distance-code bits from the current match location | Low, API correctness | Issue #587 PR #588 · trifectatechfoundation/zlib-rs |
| B08 | `deflatePrime` retains ignored high value bits and corrupts compressed output | Low, API correctness / data integrity | Issue #597 PR #598 · trifectatechfoundation/zlib-rs |
| B09 | Deflate reset retains a stale pending cursor and aborts on valid subsequent output | Low, API correctness / availability | Issue #599 PR #600 · trifectatechfoundation/zlib-rs |
| B10 | Inflate input accounting overflows after valid input exceeds the C counter width | Low, debug-build availability | Already fixed upstream (`8ee3c81`); no new issue or fix needed |
| B11 | Inflate trailer accounting overflows at the native output-counter boundary | Low, debug-build availability | Already fixed upstream (`c9e3fa7`); no new issue or fix needed |
| B12 | Inflate Window backing storage is not initialized before typed slice construction | Low, initialization-contract correctness | Public issue #612 and standalone PR #614 submitted · trifectatechfoundation/zlib-rs|
| B13 | Deflate symbol storage is borrowed as initialized bytes before its first zero fill | Low, initialization-contract correctness | Public issue #611 and standalone PR #613 submitted · trifectatechfoundation/zlib-rs|
| B14 | Stored-block Z_TREES yield resumes by reparsing payload as a header | Low, API correctness / data integrity | Reproduced on upstream `18cc7fb`; public issue #636 and standalone PR #638 submitted · trifectatechfoundation/zlib-rs |
| B15 | Public inflate checksum lags the output returned by a streaming call | Low, API correctness | Reproduced on upstream `18cc7fb`; public issue #637 and standalone PR #639 submitted · trifectatechfoundation/zlib-rs |

Severity describes the demonstrated impact, not a CVSS score. No remote exploit,
out-of-bounds write, or release-mode exploitation was established. B05 and B06
must **not** be reported as two additional pre-existing upstream defects.
Proof-authoring mistakes, resource-limit failures and exact-once anchor
collisions are not additional findings.

## Maintainer reporting status

Status updated on 2026-12-03. Public issue/PR creation and closing links were
verified at publication. Private report submission and review status were
reported by the submitter. Current CI results are not implied for newly
opened PRs.

| ID | Severity / status | Report | Fixing PR | Fork branch |
|---|---|---|---|---|
| B01 | Low; public issue and fixing PR submitted | [#583](https://github.com/trifectatechfoundation/zlib-rs/issues/583) | [#585](https://github.com/trifectatechfoundation/zlib-rs/pull/585) | `fix/crc32-zero-operator` |
| B02 | Low; fixed upstream | [#582](https://github.com/trifectatechfoundation/zlib-rs/issues/582) | [#584](https://github.com/trifectatechfoundation/zlib-rs/pull/584), merged | `fix/inflate-sync-bit-alignment` |
| B03 | Moderate; privately reported, under review | [GHSA-gfp4-v5g3-fr58](https://github.com/trifectatechfoundation/zlib-rs/security/advisories/GHSA-gfp4-v5g3-fr58) | Not published; coordinate privately | - |
| B04 | Initially reported as Moderate; maintainers handled as an ordinary bug, fixed upstream | [#594](https://github.com/trifectatechfoundation/zlib-rs/issues/594); original [private report](https://github.com/trifectatechfoundation/zlib-rs/security/advisories/GHSA-ph7r-9cmr-9cvc) | [#595](https://github.com/trifectatechfoundation/zlib-rs/pull/595), merged | - |
| B05 | Verification-work regression; reporting deferred | Awaiting completion of the Verus verification process | Planned with the formal-verification PR | - |
| B06 | Verification-harness regression; reporting deferred | Awaiting completion of the Verus verification process | Planned with the formal-verification PR | - |
| B07 | Low; fixed upstream | [#587](https://github.com/trifectatechfoundation/zlib-rs/issues/587) | [#588](https://github.com/trifectatechfoundation/zlib-rs/pull/588), merged | `fix/inflate-mark-distance-bits` |
| B08 | Low; fixed upstream | [#597](https://github.com/trifectatechfoundation/zlib-rs/issues/597) | [#598](https://github.com/trifectatechfoundation/zlib-rs/pull/598), merged | `fix/deflate-prime-mask` |
| B09 | Low; fixed upstream | [#599](https://github.com/trifectatechfoundation/zlib-rs/issues/599) | [#600](https://github.com/trifectatechfoundation/zlib-rs/pull/600), merged | `fix/deflate-reset-pending-cursor` |
| B10 | Low; already fixed upstream | No new issue | [Commit `8ee3c81`](https://github.com/trifectatechfoundation/zlib-rs/commit/8ee3c81d9b86e80c3a14928074fb382007f8aa59) | - |
| B11 | Low; already fixed upstream | No new issue | [Commit `c9e3fa7`](https://github.com/trifectatechfoundation/zlib-rs/commit/c9e3fa719140bec85c96c2f384fcac20aa676fb7) | - |
| B12 | Low; public issue and fixing PR submitted | [#612](https://github.com/trifectatechfoundation/zlib-rs/issues/612) | [#614](https://github.com/trifectatechfoundation/zlib-rs/pull/614) | `fix/inflate-window-initialization` |
| B13 | Low; public issue and fixing PR submitted | [#611](https://github.com/trifectatechfoundation/zlib-rs/issues/611) | [#613](https://github.com/trifectatechfoundation/zlib-rs/pull/613) | `fix/deflate-symbol-initialization` |
| B14 | Low; public issue and fixing PR submitted | [#636](https://github.com/trifectatechfoundation/zlib-rs/issues/636) | [#638](https://github.com/trifectatechfoundation/zlib-rs/pull/638), open | `fix/inflate-stored-trees-mode` |
| B15 | Low; public issue and fixing PR submitted | [#637](https://github.com/trifectatechfoundation/zlib-rs/issues/637) | [#639](https://github.com/trifectatechfoundation/zlib-rs/pull/639), open | `fix/inflate-adler-update-order` |

The submitted public fixing branches are in
[`optiklab/zlib-rs`](https://github.com/optiklab/zlib-rs); their PRs target
upstream `main` and use closing references to their respective issues.
Focused regressions and formatting checks passed locally, including debug
and release test runs. This does not imply that upstream CI or review is complete.

Keep B03 disclosure and public fix timing coordinated with maintainers.
The advisory links may require private access. Do not attach this combined
findings document to public issues or PRs while it contains private material.
B04 was fixed through ordinary public review; this does not establish a
maintainer severity decision for B09.

B05/B06 are verification-work regressions, not established upstream-main
defects. Their reporting is deferred until the Verus verification process
finishes, alongside the formal-verification PR, with their origin and
regression coverage clearly documented.

Full-library verification is not a prerequisite for fixing or reviewing a
bounded defect. If an affected verification branch is distributed, patch that
branch promptly. Otherwise introduce only the repaired code, with regression
coverage and transparent provenance, in incremental verification/refactor PRs.
Do not open main-targeted defect reports for code that main does not contain.
Each verification PR must state its proved scope and remaining assumptions;
whole-library certification must not be implied.

## B15: public checksum publication precedes the current output update

The public `inflate` exit assigns `stream.adler` before the Window/history
operation updates `state.checksum`. With a valid stored zlib stream encoding
`abc` and one-byte output buffers, the public C wrapper returns:

| Return | total_out | Published Adler | Expected Adler |
|---|---:|---:|---:|
| Z_OK | 1 | `0x00000001` | `0x00620062` |
| Z_OK | 2 | `0x00620062` | `0x012600c4` |
| Z_STREAM_END | 3 | `0x024d0127` | `0x024d0127` |

`libz-rs-sys\include\zlib.h:485-489` requires the checksum of all output
produced so far, except for dictionary negotiation. The internal checksum
and final trailer validation are correct in this example; the defect is
the intermediate public value, not corruption of decoded bytes or an
established memory-safety/security issue.

A baseline diff against `5dbef501d08c31190bedf07dae5d3d3a29149831` confirms
the same assignment-before-Window-update ordering. The runtime reproduction
uses the current worktree, not a separately executed baseline build.
Session artifacts: `files\public-adler-probe`,
`files\public-adler-probe-before.log` and the four
`files\public-adler-before-<profile>-<target>.log` files. Both Windows widths
and debug/release profiles reproduce the mismatch. The independent checksum in the probe
uses the Adler recurrence rather than calling the implementation under test.

After the frozen terminal proof batch, the assignment was moved after the
history/checksum updates. The existing fragmented zlib regression now asserts
the public value after every call: it fails before this repair and passes
afterward on both widths/debug-release profiles. The independent public C
probe also passes all four configurations. Public inflate compatibility
passes95 tests per x64 profile and94 per x86 profile, with one pre-existing
ignored test, including dictionary and validation-toggle tests; Clippy and
formatting pass. Logs are retained as `public-adler-regression-before.log`,
`public-adler-regression-after-<profile>-<target>.log`,
`public-adler-after-<profile>-<target>.log` and
`public-adler-compatibility-<profile>-<target>.log`.
The subsequent native-used `State::finish_adler_history` binds update policy,
enabled/disabled validation and initialized-prefix checksum/history to final
publication through a supplied mutable checksum-field loan. Its x86 proof
rejects an ordering mutation that publishes the pre-update checksum.
Scoped roots/exact pins qualify2685/0 x64 and2744/0 x86 with2/8 controls and
14 guarded native records. Receipt: session
`files\adler-publication-development\adler-publication-use-case-audit.json`.
The original C probe also passes all four configurations after this extraction.
The field-loan theorem does not establish C-header/ABI acquisition or general
public scheduling.

**Standalone upstream publication (2026-12-03).** Independently reproduced on
upstream `18cc7fb0779bbe56a2d9f419db13ee414ec4324c` (v0.6.9) in debug and
release. Published as issue [#637](https://github.com/trifectatechfoundation/zlib-rs/issues/637)
and fixing PR [#639](https://github.com/trifectatechfoundation/zlib-rs/pull/639)
(branch `fix/inflate-adler-update-order`, commit `964cfb5`), moving
`stream.adler = state.checksum as z_checksum;` after `state.window.extend(...)`
with an `assert_eq_rs_ng!` regression (`streaming_inflate_updates_adler_each_call`).
All 105 `test-libz-rs-sys` `inflate::` tests pass in debug and release.

## B14: stored-tree header yield publishes the wrong continuation

**Origin.** The `Mode::Stored` branch at pinned baseline
`5dbef501d08c31190bedf07dae5d3d3a29149831` clears the parsed LEN/NLEN cache and
returns for `InflateFlush::Trees` without selecting `Mode::CopyBlock`. Its
`inflate.rs` Git blob is `dd0b22b0222c557a1a3221b6238ef93c4da6b5fe`.
The same branch is present at current HEAD
`a988d7a06a3a415f9fdf02efb891112e097e0e73`. The final dispatcher publication
therefore retains Stored. This provenance is a direct Git-blob inspection, not
a new execution of the original-main checkout.

**Impact and reproduction.** A legal raw stored-block `Z_TREES` call finishes
the header but leaves the decoder ready to parse another header, rather than
the saved payload. Subsequent payload or following-block bytes can be treated
as LEN/NLEN; `data_type` also lacks the header-complete bit. The local pre-fix
regression `stored_tree_yield_resumes_payload_without_reparsing_header` fails
its expected CopyBlock-state assertion. Its failure is retained in session
artifact `stored-tree-yield-before.log`. This establishes an API/state-machine
correctness defect, not memory corruption or an exploitation claim.

**Repair and assurance lesson.** `finish_stored_action` now publishes CopyBlock
for Yield, whether reached after a parsed header or an incomplete payload copy;
NeedHeader still publishes the supplied mode. Its contract and publication test
are corrected accordingly. The earlier helper contract faithfully modeled the
old, incorrect yield behavior: a passing implementation/contract check was not
proof that every flush policy matched the intended API. The NoFlush/Finish
roundtrip clients excluded this Trees exit and do not establish its correctness.

**Validation.** Corrected function focus passes1/0 on x64 and parent composition
passes149/0 on both widths. Both Windows widths
pass189 inflater tests and16 release stored-dispatch tests. Four C API match/
stored tests pass debug and release per width, including
`stored_tree_boundary_resumes_with_exact_public_accounting`: empty/nonempty and
final/nonfinal bodies, header-only progress, exact counters/pointers/data_type,
retained final input tails and output guards. Strict lint, workspace formatting
and whitespace pass. The fix is later than the frozen2454 history-call snapshot
and is not covered by that snapshot's receipts.

**Standalone upstream publication (2026-12-03).** Independently reproduced on
upstream `18cc7fb0779bbe56a2d9f419db13ee414ec4324c` (v0.6.9) in debug and
release, including both `Z_DATA_ERROR` on `"abcd"` and silent output truncation
on payload `01 00 fe ff 41`. Published as issue
[#636](https://github.com/trifectatechfoundation/zlib-rs/issues/636) and fixing
PR [#638](https://github.com/trifectatechfoundation/zlib-rs/pull/638) (branch
`fix/inflate-stored-trees-mode`, commit `67667d6`), setting
`mode = Mode::CopyBlock;` before the `InflateFlush::Trees` return with an
`assert_eq_rs_ng!` regression (`stored_block_trees_resumes_payload`). All 105
`test-libz-rs-sys` `inflate::` tests pass in debug and release.

## B13: symbol storage initialization before typed borrowing

**Origin.** At pinned baseline
`5dbef501d08c31190bedf07dae5d3d3a29149831`, deflate initialization allocates raw
bytes and constructs SymBuf without initializing its backing region.
`State::init_block` calls `SymBuf::clear`, which first obtains a full
`&mut [u8]` through `WeakSliceMut::as_mut_slice`, then fills it with zero.
The Rust allocator uses `alloc`, not `alloc_zeroed`. The four relevant Git
blobs are exported byte-for-byte, checked against their original Git object
IDs, and SHA256-recorded under
`verus\evidence\2026-11-25-symbol-owner\baseline`.

**Contract violation.** The same pinned Rust slice requirements cited in B12
apply: reference creation requires initialized elements. A later zero fill
does not justify the earlier full typed borrow. This is an initialization
contract violation, not just a stronger zero-content proof target. No
runtime crash, dynamic UB-detector result, remote impact or exploit is claimed.

**Repair.** Actual `SymBuf::initialize_block` now borrows the backing range as
`MaybeUninit<u8>`, performs the existing single zeroing pass, and establishes
initialized storage before byte access. Its empty-prefix accessor borrows
only the logical prefix, not the uninitialized tail. The tree and cost resets
retain their native ordering. The owner proof checks exact zero contents,
empty token/frequency ledgers, untouched tree tails and permission release;
it does not assert persistent State or C allocator ownership.

**Regression and evidence.**
`deflate::symbol_buffer_tests::block_initialization_accepts_uninitialized_symbol_storage`
starts with `MaybeUninit` cells, checks empty access before initialization,
initializes/appends/reinitializes, and checks tree tails and external canaries
at capacities1,2,128 and32768. Its passing native run alone does not diagnose
the old undefined behavior. A separately checked allocated client starts with
an uninitialized canonical permission and frees the recovered resource.
The owner/client focus results are5/0 and1/0 per width; unrestricted roots and
exact pins pass2100/0. Eight controls per width pass (two equivalents, five
semantic rejections and one overlapping-borrow rejection), and the complete
evidence audit is retained at
`verus\evidence\2026-11-25-symbol-owner\audit.json`.

No upstream report, commit or PR was published for B13.

## B12: Window initialization before typed borrowing

**Origin.** Direct reads of Git blobs at
`5dbef501d08c31190bedf07dae5d3d3a29149831` show `inflate::init` obtaining
`allocate_slice_raw::<u8>` storage, constructing Window and publishing State
without initializing the Window bytes. The original `Window::extend` obtains
full typed mutable slices through `WeakSliceMut::as_mut_slice`, including before
copying the first input. The Rust allocator returns uninitialized storage.
This is not only a stronger condition introduced by the new owner proof.

**Contract violation.** Rust1.100's `slice::from_raw_parts_mut` requires all
elements to be properly initialized, even when the caller intends to write
before reading. Its pinned source is
`library/core/src/slice/raw.rs` at Rust commit
`0ef1bc386059596dada8fb65b50425aab2ea637a`, lines148-168. A copy is retained in
`verus\evidence\2026-11-23-window-initialize\rust-1.100-slice-raw.rs`.
Forming the original full `&mut [u8]` does not discharge that requirement.
No exploit, remote impact or dynamic UB-detector result is claimed.

**Repair.** `inflate::init` invokes the actual checked
`Window::initialize_storage` before publishing State. The method forms
`&mut [MaybeUninit<u8>]`, then fills the entire backing range, including padding,
with zero using the existing shared fill kernel. It preserves empty history
and the allocation/ownership frame. This adds one full Window initialization
per new inflate State; reset does not clear backing storage. The standalone
upstream fix need not carry the separate Verus tool changes.

**Regression.**
`inflate::tests::init_initializes_window_with_nonzero_custom_allocation`
uses a nonzero, deliberately offset custom allocation, verifies complete
Window zeroing for raw/zlib/gzip initialization, and checks release and external
canaries. The pre-fix run fails at `assert!(initialized)`; the repaired test
passes on Windows x64/x86. The fixture itself starts with initialized bytes,
so it tests the repair rather than reproducing UB. The proof caller, unlike
this native fixture, starts with an uninitialized permission and establishes
the required initialized-storage invariant through the actual method.

Replay:

```powershell
cargo +1.100.0 test -p zlib-rs --lib init_initializes_window_with_nonzero_custom_allocation --offline --target x86_64-pc-windows-msvc
cargo +1.100.0 test -p zlib-rs --lib init_initializes_window_with_nonzero_custom_allocation --offline --target i686-pc-windows-msvc
```

Function focus passes1/0 for the initializer and1/0 for its allocated caller.
Full-root qualification is tracked in `verification-results.md`.
C callback validity, the combined allocation ownership split and complete
State induction are still open; this is not whole-library verification.

## B11: output-counter overflow while processing a trailer

The actual `State::dispatch`, in `Mode::Check`, used
`self.total += self.writer.len()`. That exact expression is present in pinned
local main `5dbef501d08c31190bedf07dae5d3d3a29149831`. Unlike B10's C-width input
counter, this total has native `usize` width. The public inflate exit already
used `wrapping_add`; only the trailer-path addition lacked explicit wrapping.

The Windows x86 debug reproduction was run in the pre-fix verification
worktree, not a clean baseline checkout. It uses a valid **zlib** stream, not
a gzip stream, supplying65537 stored blocks of65535 zero bytes and reaching
`u32::MAX` decoded bytes, then one final decoded byte and the correct Adler32
trailer. The final addition panicked at `inflate.rs:1260` before the fix and
aborted across the non-unwinding C entry point. The retained original log is
`verus\evidence\2026-11-21-output-counter-original-x86.log`.
The observed `0xc0000409` termination code is not evidence of a stack-buffer
overwrite. Release-mode addition already wrapped; no release exploit, memory
corruption or remote attacker reachability was established. The corresponding
64-bit overflow was not reproduced.

Both output-total sites now reach the same `inflate::output_count::add` helper
through the checked `checkpoint`/`finish` accounting producers.
The same-source proof establishes addition modulo `usize::MAX + 1`; separate
append and projection lemmas connect an unbounded total to the low32 bits used
by gzip ISIZE. That gzip projection is a proof obligation, not the format of
the reproducer. Caller ownership and the correctness of the supplied
written-byte count remain separate obligations.

The regression allocates bounded input/output buffers, rather than a4 GiB
object, and does not forge counters. It checks final `StreamEnd`, wrapped total,
checksum, exact consumption and the untouched trailing input byte. It passes
on Windows x86 in debug and release and is ignored by default because it
processes4 GiB:

```powershell
cargo test -p libz-rs-sys --target i686-pc-windows-msvc --test zlib_header output_counter_wraps_when_the_final_payload_reaches_the_trailer -- --ignored --exact
cargo test -p libz-rs-sys --target i686-pc-windows-msvc --release --test zlib_header output_counter_wraps_when_the_final_payload_reaches_the_trailer -- --ignored --exact
```

Fixed-run logs are retained as
`verus\evidence\2026-11-21-output-counter-fixed-x86-debug.log` and
`verus\evidence\2026-11-21-output-counter-fixed-x86-release.log`.

## B10: input-counter overflow at the C-width boundary

The actual inflate and inflateSync input-accounting sites used checked Rust
`+=` on `c_ulong`. Both expressions are present in pinned local main
`5dbef501d08c31190bedf07dae5d3d3a29149831`. On Windows x86-64 that counter is32
bits, although the consumed count is a64-bit `usize`. Valid input can therefore
cross the counter boundary without exhausting a buffer or violating the API.
With overflow checks enabled, the addition panics and crossing the non-unwinding
C entry point aborts the process. The observed Windows termination status was
`0xc0000409`; it is not evidence of an actual stack-buffer overwrite.
Release wrapping behavior was already correct at these two additions.

The retained prior-session debug reproduction,
`verus\evidence\2026-11-20-input-counter-prior-debug-reproduction.log`,
reached `u32::MAX` using valid
empty stored blocks, then aborted on the next ordinary inflate update.
The normal and sync checked additions share the same arithmetic defect; the
post-fix public regression exercises both paths. It processes more than8 GiB
in total without manually changing `total_in`, checks exact wrapped counts,
unchanged output and final `StreamEnd`, and passes debug and release.

```powershell
cargo test -p libz-rs-sys --test inflate_sync input_counter_wraps_after_valid_streaming_and_sync_input -- --ignored --exact
cargo test -p libz-rs-sys --release --test inflate_sync input_counter_wraps_after_valid_streaming_and_sync_input -- --ignored --exact
```

The fix uses the native-called `inflate::input_count::add` at both sites.
Its same-source proof establishes addition modulo `c_ulong::MAX + 1`,
including truncation of a wider consumed count. Checked mathematical append
and chunking lemmas retain correspondence to an unbounded total. This does
not prove that the surrounding raw-pointer code computes the right consumed
count, nor does the Windows qualification establish every platform.
The expensive public regression is ignored by default and was explicitly
enabled in this qualification. No remote exploit, memory corruption or
release-mode availability failure is established.

## Reproduction setup

Use an isolated checkout of the affected revision. Do not reset or discard the
verified-twin worktree: its fixes, proof extraction and evidence are interleaved.
The current fork is already repaired, so the positive reproducers below should
return normally there.

The following standalone probe covers B01-B05. Under the checkout being tested,
create `bug-repro\Cargo.toml` and `bug-repro\src\main.rs` with the contents below.
The empty `[workspace]` makes the probe independent of the repository workspace.
It depends on the **local** C API crate; do not accidentally test the published
crate instead.

`bug-repro\Cargo.toml`:

```toml
[package]
name = "zlib-bug-repro"
version = "0.0.0"
edition = "2021"
publish = false

[workspace]

[dependencies]
libz-rs-sys = { path = '..\libz-rs-sys' }
```

`bug-repro\src\main.rs`:

```rust
use libz_rs_sys::{
    crc32_combine_op, inflate, inflateEnd, inflateInit2_, inflatePrime, inflateSync,
    z_stream, zlibVersion, Z_BUF_ERROR, Z_DATA_ERROR, Z_NO_FLUSH, Z_OK, Z_STREAM_END,
};

fn main() {
    let case = std::env::args().nth(1).expect("supply a probe case");
    if case == "crc-zero" {
        assert_eq!(crc32_combine_op(0x1234_5678, 0x9abc_def0, 0), 0x9abc_def0);
        println!("crc-zero returned the second CRC");
        return;
    }

    let mut stream = z_stream::default();
    let mut input = [0u8; 34];
    let mut output = [0xa5u8; 512];
    unsafe {
        assert_eq!(
            inflateInit2_(
                &mut stream,
                -15,
                zlibVersion(),
                core::mem::size_of::<z_stream>() as i32,
            ),
            Z_OK
        );
        match case.as_str() {
            "sync-align" => {
                assert_eq!(inflatePrime(&mut stream, 16, 1), Z_OK);
                assert_eq!(inflatePrime(&mut stream, 9, 0x1fe), Z_OK);
                input[0] = 0xff;
                stream.next_in = input.as_mut_ptr();
                stream.avail_in = 1;
                assert_eq!(inflateSync(&mut stream), Z_OK);
                assert_eq!((stream.avail_in, stream.total_in), (0, 1));
            }
            "primed-fast" => {
                assert_eq!(inflatePrime(&mut stream, 16, 3), Z_OK);
                assert_eq!(inflatePrime(&mut stream, 2, 0), Z_OK);
                // Padding keeps the known bad one-byte rewind inside the allocation.
                let supplied = input.as_mut_ptr().add(2);
                stream.next_in = supplied;
                stream.avail_in = 32;
                stream.next_out = output.as_mut_ptr();
                stream.avail_out = output.len() as u32;
                assert_eq!(inflate(&mut stream, Z_NO_FLUSH), Z_STREAM_END);
                assert_eq!(stream.next_in, supplied);
                assert_eq!(stream.avail_in, 32);
                assert_eq!((stream.total_in, stream.total_out), (0, 0));
                assert_eq!(output, [0xa5; 512]);
            }
            "sync-null" | "sync-partial-null" | "sync-empty-control" => {
                let partial = case == "sync-partial-null";
                if partial {
                    assert_eq!(inflatePrime(&mut stream, 8, 0), Z_OK);
                } else {
                    assert_eq!(inflatePrime(&mut stream, 16, 0), Z_OK);
                    assert_eq!(inflatePrime(&mut stream, 16, 0xffff), Z_OK);
                }
                if case == "sync-empty-control" {
                    stream.next_in = input.as_mut_ptr();
                }
                let supplied = stream.next_in;
                assert_eq!(stream.avail_in, 0);
                assert_eq!(
                    inflateSync(&mut stream),
                    if partial { Z_DATA_ERROR } else { Z_OK }
                );
                assert_eq!(stream.next_in, supplied);
                assert_eq!((stream.avail_in, stream.total_in, stream.total_out), (0, 0, 0));
            }
            "retry-null" => {
                input[0] = 0x05;
                stream.next_in = input.as_mut_ptr();
                stream.avail_in = 1;
                stream.next_out = output.as_mut_ptr();
                stream.avail_out = 1;
                assert_eq!(inflate(&mut stream, Z_NO_FLUSH), Z_OK);
                assert_eq!(stream.avail_in, 0);
                stream.next_in = core::ptr::null_mut();
                assert_eq!(inflate(&mut stream, Z_NO_FLUSH), Z_BUF_ERROR);
                assert_eq!((stream.total_in, stream.total_out), (1, 0));
                assert_eq!(stream.avail_out, 1);
                assert_eq!(output, [0xa5; 512]);
            }
            _ => panic!("unknown probe case"),
        }
        assert_eq!(inflateEnd(&mut stream), Z_OK);
    }
    println!("{case} returned the expected result and accounting");
}
```

Build first, then run each case in a **separate, bounded process**. B01 hangs on
the affected implementation; B03-B05 can abort the process on affected builds.
Rust 1.99.1 / Windows x86-64 MSVC was used for the retained unsafe-precondition
failure transcripts. Other toolchains may diagnose undefined behavior
differently; absence of a panic in release mode is not evidence of safety.

```powershell
cargo +1.99.1 build --manifest-path .\bug-repro\Cargo.toml
$exe = (Resolve-Path .\bug-repro\target\debug\zlib-bug-repro.exe).Path
foreach ($case in @(
    'crc-zero', 'sync-align', 'primed-fast', 'sync-null',
    'sync-partial-null', 'sync-empty-control', 'retry-null'
)) {
    $process = Start-Process -FilePath $exe -ArgumentList $case -NoNewWindow -PassThru
    if (-not $process.WaitForExit(5000)) {
        Stop-Process -Id $process.Id
        $process.WaitForExit()
        Write-Output "$case timed out"
    } else {
        Write-Output "$case exit=$($process.ExitCode)"
    }
}
```

Only the process started for that case is stopped. On the repaired fork all
seven cases should exit zero. The two verification-only regressions require
their affected intermediate verification code or the explicitly described
local fault-injection checks below; main alone does not reproduce them.

## B01 - Zero CRC combination operator does not terminate

**Affected files:** main `zlib-rs\src\crc32\combine.rs`,
`multmodp` (main line 26) and `crc32_combine_op`;
`libz-rs-sys\src\lib.rs::crc32_combine_op` forwards to it.

**Reproduce:** run the `crc-zero` case. It calls
`crc32_combine_op(0x1234_5678, 0x9abc_def0, 0)`.
The original program failed to return within a two-second bounded run.
The bounded runner above reports a timeout on the affected implementation.
The repaired polynomial implementation returns `0x9abc_def0`.

**Cause:** `multmodp` starts with mask `1 << 31` in an unconditional loop.
Its only return is nested under `a & m != 0`. With `a == 0`, that branch is
never entered. After 32 shifts, `m` becomes zero and stays zero forever.

**Qualification for the issue:** the C API documents `op` as an operator
generated by `crc32_combine_gen`; those operators are nonzero. No route from
ordinary compressed input to a malicious operator was shown, and analogous
native-zlib code also assumes a nonzero operator. Report this as **Low
robustness / public Rust totality hardening**, not a valid-stream RFC failure
or a demonstrated security vulnerability. Maintainers may reasonably classify
it as input outside the intended C API workflow.

**Minimal fix on main:** return zero for the zero polynomial operand before
the existing loop:

```rust
if a == 0 {
    return 0;
}
```

Keep the nonzero early-return behavior. The verified fork additionally bounds
the loop with `while m != 0` and returns the accumulator after the loop,
proving termination and the polynomial product for every `u32` operand pair.
Do not copy the proof annotations into a runtime-only PR.

**Regression coverage:** add zero-operator cases with several checksum pairs,
identity-operator cases with `0x8000_0000`, and retain the generated-operator
differential test. Existing repaired-fork selectors:

```powershell
cargo test -p zlib-rs --lib --features __internal-api zero_crc_operator_is_total
cargo test -p zlib-rs --lib --features __internal-api identity_crc_operator
cargo test -p zlib-rs --lib --features __internal-api test_crc32_combine
```

## B02 - Sync alignment corrupts buffered marker bytes

**Affected file:** main
`zlib-rs\src\inflate\bitreader.rs::BitReader::start_sync_search`,
main lines 151-165, especially line 154. In the verified fork the actual drain
body is extracted to
`zlib-rs\src\inflate\bitreader\sync_buffer.rs::drain_sync_buffer`.

**Reproduce:** run `sync-align`. Raw initialization uses window bits `-15`.
Prime 16 bits with `1`, then 9 bits with `0x1fe`, provide the single byte
`0xff`, and call `inflateSync`.

**Expected:** discard the one partial-octet bit, search buffered
`00 00 FF` followed by supplied `FF`, return `Z_OK`, consume one supplied byte.
**Observed before repair:** `Z_DATA_ERROR`; the buffered bytes instead became
`02 00 FC`.

**Cause:** DEFLATE bits are held least-significant-first. Discarding the
partial low-order bits requires a right shift, not a left shift.

**Minimal fix on main:**

```diff
- self.bit_buffer <<= self.bits_used & 7;
+ self.bit_buffer >>= self.bits_used & 7;
```

Leave the bit-count adjustment and byte-drain order unchanged. The PR does not
need the extracted `sync_buffer.rs` module or any Verus dependency.

**Regression coverage:** test all alignments 0 through 7, successful marker
recovery and exact input accounting. The repaired-fork public regression is:

```powershell
cargo test -p libz-rs-sys --test inflate_sync sync_preserves_buffered_bytes_after_bit_alignment -- --exact
```

The original public regression failed at alignment 1 and passed all offsets
after the repair. This is Low correctness/recovery impact, not a demonstrated
memory-corruption exploit.

## B03 - Primed whole bytes invalidate fast-path rewind accounting

**Affected files:** main `zlib-rs\src\inflate.rs`,
both fast-entry gates in `State::len_and_friends` (main lines 571 and 627),
`inflate_fast_help` cleanup (main lines 2148-2149), and input accounting in
`inflate`. `BitReader::return_unused_bytes` in
`zlib-rs\src\inflate\bitreader.rs` performs the raw-pointer rewind.

**Reproduce:** run `primed-fast`. Before the first raw inflate call, prime 16
bits with `3`, then 2 bits with `0`. Supply 32 zero input bytes and 512 output
bytes. These are legal priming widths, with 18 buffered bits in total.

The probe intentionally supplies an input pointer two bytes inside its backing
allocation. This keeps the known bad one-byte rewind inside that allocation
while still exposing the invalid supplied-input accounting. Do not remove the
padding merely to force an out-of-allocation pointer operation.

**Expected:** the primed final fixed block and its end-of-block symbol are
already complete. Return `Z_STREAM_END`, write no bytes, consume no supplied
input, and leave the supplied pointer and `avail_in` unchanged.

**Observed before repair:** `attempt to subtract with overflow` during native
input accounting. Through the non-unwinding C ABI this can abort the process.
The retained original witness is in
`verus\evidence\2026-11-15-primed-fast-entry-original-reproduction.log`.

**Cause:** after the 3-bit block header, 15 primed bits remain. Fast refill
loads six supplied bytes and raises the buffer count to 63. Decoding the 7-bit
end-of-block symbol leaves 56 bits. Cleanup rewinds seven bytes, although only
six supplied bytes were read. One whole byte came from priming, not this input
slice. The old fast-entry gates checked input/output capacities but not the
cleanup assumption that fewer than 8 bits were buffered on entry.

**Minimal fix on main:** require
`bits_in_buffer() < 8` at **both** fast-entry gates. Use `self.bit_reader` at
the outer gate and the local `bit_reader` at the inner gate. Otherwise continue
through the existing slow path, which correctly consumes primed bytes.
Do not merely remove the accounting assertion, use wrapping subtraction, or
globally prohibit legal priming of whole bytes. An optional fast-helper
debug assertion can document, but cannot replace, the two caller checks.

**Regression coverage:** the exact public case and native 10/17/18/24/32-bit
boundaries must return end-of-stream with unchanged cursor/availability and
zero input/output totals. The repaired-fork tests are:

```powershell
cargo test -p libz-rs-sys --test inflate_sync prime_does_not_rewind_unconsumed_input -- --exact
cargo test -p zlib-rs --lib --features __internal-api prime_preserves_input_cursor_after_primed_end_of_block
cargo test -p libz-rs-sys --test inflate_sync --release prime_does_not_rewind_unconsumed_input -- --exact
```

**Impact:** Medium availability/unsafe-boundary defect. Without backing-prefix
padding, the calculated rewind also violates the allocation's pointer bounds.
Unchecked accounting may wrap in builds without overflow checks. Neither an
out-of-bounds write nor a working release-mode exploit was established.

## B04 - Buffered sync with null/zero input constructs an invalid slice

**Affected file:** main `zlib-rs\src\inflate.rs::sync`, main line 2494
(`from_raw_parts`); public entry
`libz-rs-sys\src\lib.rs::inflateSync`.

**Reproduce:** run `sync-null` and `sync-partial-null` separately.

* Complete marker: initialize raw, prime 16 zero bits, then 16 bits with
  `0xffff`; leave `next_in = null`, `avail_in = 0`; call `inflateSync`.
* Partial marker: initialize raw, prime 8 zero bits; use the same null/zero
  input; call `inflateSync`.
* Run `sync-empty-control` to repeat the complete marker with a nonnull pointer
  but still zero supplied input.

**Expected:** complete marker returns `Z_OK`; partial marker returns
`Z_DATA_ERROR`. Both consume zero supplied bytes. The pointer, `avail_in`
and input/output totals remain unchanged.

**Observed before repair:** both null cases abort with
`slice::from_raw_parts requires the pointer to be aligned and non-null`,
Windows exit `0xc0000409` (`-1073740791`). The nonnull/zero control succeeds.
Rust requires a nonnull pointer even for an empty slice.

**Cause:** the exhaustion guard returns early only when there is no supplied
input **and** fewer than 8 bits are buffered. With primed whole bytes the
function proceeds to unconditional raw-slice construction, even when the
entire sync marker is already buffered.

**Minimal fix on main:**

```rust
let slice = if stream.avail_in == 0 {
    &[]
} else {
    // SAFETY: the caller supplies a valid nonempty input range.
    unsafe { core::slice::from_raw_parts(stream.next_in, stream.avail_in as usize) }
};
```

Keep buffered-byte search, marker continuation and accounting unchanged.
Do not just return `Z_BUF_ERROR` for every zero-input call: a complete buffered
marker must still be recognized.

**Regression coverage:** test complete/partial markers with null and nonnull
zero-length inputs and verify pointer/availability/totals:

```powershell
cargo test -p libz-rs-sys --test inflate_sync sync_handles_empty_input_with_buffered_marker -- --exact
cargo test -p libz-rs-sys --test inflate_sync --release sync_handles_empty_input_with_buffered_marker -- --exact
```

Genuine before/after outputs and the original public probe are retained in
`verus\evidence\2026-11-15-sync-null-final-*.log`,
`verus\evidence\2026-11-15-sync-null-fixed-public-probe.log` and
`verus\evidence\2026-11-15-sync-null-probe`.
This is a distinct, pre-existing caller defect, not the new-adapter regression
in B05.

## B05 - Newly extracted reader adapters mishandle legal empty retries

**Affected file:** the intermediate verified-twin
`zlib-rs\src\inflate\bitreader.rs`, particularly the newly extracted
count/field/table/fill input adapters. The latest dispatcher uses
`BitReader::read_header_and_tables`; the underlying empty-input rule is unchanged.

**Origin:** introduced while replacing direct native field decoding with
slice-input verified kernels. This defect is **not** established on unmodified
main and does not justify a separate upstream runtime-fix PR.

**Reproduce on the affected intermediate verification code:** run `retry-null`.
Supply the single byte `0x05` to a raw inflater with writable output space.
The parser consumes it and waits for more count-header bits, retaining five
buffered bits. Set `next_in = null` while `avail_in` remains zero, then retry
`inflate` without supplying more data.

**Expected:** `Z_BUF_ERROR`, one byte consumed in total, no output, and no
loss of parser state. **Observed before repair:** an unsafe-precondition
panic at the extracted count adapter, followed by non-unwinding process abort
(`0xc0000409` on the recorded Windows toolchain).

The broken verification snapshot was not committed. To check the regression
mechanism against newer adapter code, in a **disposable verification checkout**
replace only the header adapter's empty/nonempty input selection with
unconditional `from_raw_parts(self.ptr, self.bytes_remaining())`, then run
`retry-null`. This is explicit fault injection, not a claim that current main
contains the new adapter. Do not commit the injected fault.

**Fix:** before constructing an input slice, return/use `&[]` when the pointer
range is empty; require raw-pointer/lifetime validity only for nonempty input.
Apply the rule consistently to `as_slice`, generic fill and every extracted
field/table/header adapter. The slice-based Verus kernel's proof does not
establish the native raw-pointer adapter's safety.

**Regression coverage:** exercise all small public chunk schedules with null
on exhausted retries, plus native buffered counts 0..64 and fill targets 0..64:

```powershell
cargo test -p libz-rs-sys --test dynamic_header dynamic_header_resumes_at_every_input_chunk_size_without_losing_partial_fields -- --exact
cargo test -p zlib-rs --lib --features __internal-api null_empty_input_preserves_buffered_state_across_input_adapters
```

Original failure transcripts are session artifacts named
`null-empty-header-before.stdout.log` and
`null-empty-header-before.stderr.log`; unlike the B04 retained evidence above,
these session files are not portable checkout attachments. The probe and exact
public regression are the self-contained reporting material.

**PR placement:** include the repaired adapters and these regressions in the
initial verification/refactor PR. If an affected verification branch has
already been published, fix that branch first; do not manufacture a main-only
patch for adapters that are absent there.

## B06 - Duplicate control names overwrite qualification evidence

**Affected file:** the new `verus\check-negative-controls.ps1`, case-name
validation and the per-case `Join-Path $EvidenceDirectory $case.Name` loop.
There is no `verus` tree on the checked main commit.

**Actual historical reproduction:** two distinct control entries were named
`wrong-header-loop-input-suffix`. Both were selected and both used the same
case directory. The second verification overwrote the first source/logs;
the aggregate kept two entries with the same name and the runner exited zero.
The affected, rejected run is
`controls-1efbfbc2c966464599f1a142a3e01c8e`. Its retained aggregate contains
two entries with that name, each reporting 418 verified/1 error; those counts
do not make the overwritten evidence valid.

The collision mechanism can be reproduced without running Verus:

```powershell
$root = Join-Path $env:TEMP ('control-collision-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $root | Out-Null
$cases = @(
    @{ Name = 'same-control'; Body = 'first mutation' },
    @{ Name = 'same-control'; Body = 'second mutation' }
)
$results = foreach ($case in $cases) {
    $directory = Join-Path $root $case.Name
    New-Item -ItemType Directory -Path $directory -Force | Out-Null
    Set-Content -LiteralPath (Join-Path $directory 'source.txt') -Value $case.Body
    [pscustomobject]@{ control = $case.Name; claimed_success = $true }
}
$results.Count                         # 2 claimed results
@(Get-ChildItem -LiteralPath $root -Directory).Count  # only 1 case directory
Get-Content -LiteralPath (Join-Path $root 'same-control\source.txt')
# second mutation: the first source has been lost
```

On Windows, names differing only in case also collide. The example creates
only its own fresh temporary directory; it does not modify real proof evidence.

**Fix:** give every case a unique name and reject duplicate/case-colliding names
**before selection, source copying or verification**. The repaired runner uses
PowerShell's case-insensitive grouping:

```powershell
$duplicateCases = @($cases | Group-Object -Property Name | Where-Object Count -gt 1)
if ($duplicateCases.Count -gt 0) {
    throw "Control names must be unique: $($duplicateCases.Name -join ', ')"
}
```

The decoded-length-loop case is now
`wrong-symbol-length-loop-input-suffix`; the original wire-loop case retains
`wrong-header-loop-input-suffix`. Affected evidence must be discarded from
acceptance and regenerated, not merely renamed.

**Regression checks:** the guard must reject identical names and names differing
only in case; it must accept distinct names. In a disposable harness copy,
rename the decoded-length-loop case back to the wire-loop name, then try
selecting just that name: the runner must fail before copying/verifying cases.
Repeat with case-only variation. Valid runs must reconcile unique case names,
one directory per result, and all final source hashes. The historical replacement
focused run and subsequent frozen-source audits exercised this.

**PR placement:** include this fix in the initial Verus harness PR, or in a
separate harness-only PR if the buggy runner is already published. It is an
assurance-integrity defect, not a runtime zlib defect.

## B07 - `inflateMark` omits distance-code bits

**Severity:** Low, API correctness. A valid compressed stream and ordinary
output/input chunking produce an incorrect current-code position. Consumers
using `inflateMark` to index or seek within compressed data can record the
wrong bit position. The demonstrations do not establish memory corruption,
availability impact or exploitation.

**Origin and affected code:** pre-existing on local main
`5dbef501d08c31190bedf07dae5d3d3a29149831`, independently reproduced from an
archive of that exact commit with only the regression test added.
In `zlib-rs\src\inflate.rs`, main lines782 and1507 drop the selected distance
leaf's bits in `State::len_and_friends` and `State::dispatch`, respectively,
without adding those bits to `self.back`. Root/subtable bits and extra bits
are added, but the distance leaf is omitted. `mark` at main2605-2618 exposes
that counter through `libz-rs-sys::inflateMark`.

The public API documents the upper return value as the number of bits from
the current bit position back to the start of the literal or length/distance
pair being processed. This therefore must include the distance Huffman code,
not just the length code, extra bits and any subtable root contribution.

**Minimal reproductions:** initialize raw inflate with `windowBits = -15`,
provide a two-byte output capacity, and call `inflate` with `Z_NO_FLUSH`.
These final fixed blocks are independently accepted by Python's local native
zlib as `AAAA` and twenty `A` bytes, respectively:

| Input bytes | Input schedule | State when querying `inflateMark` | Observed upper/lower values | Required upper/lower values |
|---|---|---|---|---|
| `73 04 02 00` | Supply all four bytes | Literal A and one byte of a length3/distance1 match emitted; match awaits output | `7 / 1` | `12 / 1` |
| `73 c4 02 00` | Supply three bytes, then the last byte in a second call | First call suspends distance decoding; second emits one byte of the length19/distance1 match | `9 / 1` | `14 / 1` |

Both use seven length-code bits and five distance-code bits. The second also
uses two length-extra bits. The lower value1 is correct; the upper value is
five bits too small. The output capacity forces the slow decoder paths.
Before resuming the second case, the intermediate upper value9 is correct:
the incomplete distance code has not been consumed yet.

**Executable regression:** `libz-rs-sys\tests\inflate_mark.rs` contains two
independent public-API tests. In a disposable checkout of the affected main,
create `libz-rs-sys\tests` if absent, copy only this test file from the fork,
and run:

```powershell
cargo test -p libz-rs-sys --test inflate_mark --quiet
```

Both tests fail before the fix with `7 != 12` and `9 != 14`. This was observed
both in the verification worktree before repair and in
`verus\target\inflate-mark-main-5d7793e716424715834cead03a2df27c`, whose runtime
source is the exact main archive. No verifier is needed for either test.

**Minimal main-based fix:** in each of the two slow distance branches,
immediately after the existing `drop_bits(here.bits)`, add:

```rust
self.back += here.bits as usize;
```

The verified twin already performs the drop inside its checked helper, so the
same addition is made immediately after root-bit accounting in each caller.
Do not double-count root bits or alter suspension behavior. Both regressions
now pass; all164 native library tests, public header4/sync3 and qualified
lint/format checks also pass. Full formal `inflateMark`/State accounting and
other backends remain open; the functional fix is not a claim of whole-API
verification.

**PR placement:** a standalone native fix plus the two regression tests, based
on the intended main revision. Do not copy the fork's whole `inflate.rs` or
include its proof extraction. Published as
[issue #587](https://github.com/trifectatechfoundation/zlib-rs/issues/587) and
[fixing PR #588](https://github.com/trifectatechfoundation/zlib-rs/pull/588)
from `fix/inflate-mark-distance-bits`.

## B08 - `deflatePrime` retains ignored high value bits

**Severity:** Low, functional correctness/data integrity. Valid public API calls
can silently produce invalid compressed output while compression reports
`Z_STREAM_END`. This requires use of the priming API; no memory-corruption,
out-of-bounds-access or remote-exploit claim is established.

**Affected source:** main `zlib-rs\src\deflate.rs:566-606`, function `prime`,
especially the `bits_valid == 0` assignment at588. The public C entry point
is `libz-rs-sys\src\lib.rs:1725-1728`; its contract at1708-1709 says to insert
only the requested least-significant bits. Zero is also an accepted width.
The source was unchanged from local main `5dbef501d08c31190bedf07dae5d3d3a29149831`
when the public reproducer failed.

**Cause:** the empty-register branch assigns the entire sign-extended
`value as u64` without masking to the number of inserted bits. The nonempty
branch already masks. A zero-width call with `value == -1` therefore leaves
`bit_buffer == u64::MAX` while `bits_valid == 0`. Subsequent writes OR their
bits into this contaminated register. Positive widths with ignored high bits
also violate the documented clean-register invariant.

**Minimal public reproduction:**

1. Initialize a raw deflater using `deflateInit2_`, level6, method8,
   windowBits=-15, memLevel8 and strategy0.
2. Call `deflatePrime(&stream, 0, -1)`, which returns `Z_OK`.
3. Compress `ABCABC` with128 output bytes and `Z_FINISH`.
4. Compression returns `Z_STREAM_END`, but produces
   `ff ff ff ff ff ff ff ff` instead of the unprimed output
   `73 74 72 76 74 72 06 00`.

Python zlib1.3.1 independently decodes the unprimed bytes to `ABCABC` and
rejects the corrupted bytes with `invalid block type`. A second witness uses
`deflatePrime(1, -1)`: its output differs from `deflatePrime(1, 1)`, although
both calls must insert the same single bit.

The complete public-API reproducer is
`libz-rs-sys\tests\deflate_prime.rs`. To reproduce against the original source,
choose an unused worktree path and run these commands from the fork root:

```powershell
git worktree add --detach ..\zlib-rs-b08-repro 5dbef501d08c31190bedf07dae5d3d3a29149831
New-Item -ItemType Directory -Force ..\zlib-rs-b08-repro\libz-rs-sys\tests
Copy-Item .\libz-rs-sys\tests\deflate_prime.rs ..\zlib-rs-b08-repro\libz-rs-sys\tests\deflate_prime.rs
Set-Location ..\zlib-rs-b08-repro
cargo +1.99.1 test -p libz-rs-sys --test deflate_prime
```

Both tests fail before the fix. The original failing transcript is retained
in the session's `files\deflate-prime-original-public-reproduction.log`.
Do not reset or discard the verified-twin worktree to obtain the old source.

**Minimal main-based fix:** mask the empty-register assignment just as the
other branch does:

```rust
if state.bit_writer.bits_valid == 0 {
    state.bit_writer.bit_buffer = value64 & ((1u64 << put) - 1);
}
```

Keep the existing nonempty branch and subsequent count/flush/shift logic.
The existing validation bounds `put` to0..32, so the mask has no64-bit shift.
A zero-width mask is zero. No accepted-width or error-policy change is needed.

The verified twin instead shares the repaired insertion in
`zlib-rs\src\deflate\prime_bits.rs`, proving exact low-first bit append,
complete word/count results and preservation of zero unused bits.
Its focused producer/proof check passes6/0 and canonical dependencies63/0.
Fresh48d8/44ac qualifies1120/0 with167 bindings; seven controls pass, including
semantic rejection of the original unmasked empty-register assignment.
All183 source identities and1281 case-input hashes reconcile. This is not a
full `deflatePrime` caller/ownership theorem.
The two public regressions now pass in debug and release, covering zero-width
values, selected widths1/7/8/15/16, negative/high-bit values, and repeated
calls after partial and whole-byte prefixes.

**PR placement:** a standalone one-line native masking fix plus
`deflate_prime.rs`. Do not carry the `prime_bits` extraction, proof modules,
CRC work or this combined sensitive report into that main-based PR.
No issue, PR or private advisory has been submitted for B08.

## B09 - Deflate reset retains the pending cursor

**Severity: Low, API correctness / availability (reassessed 2026-11-17).**
Valid public C-API calls abort the process in both debug and release
after `deflateReset` or `deflateResetKeep`. No out-of-bounds write or memory
corruption was demonstrated. The observed Windows status `0xc0000409`
(`STATUS_STACK_BUFFER_OVERRUN`) is the fail-fast termination of a non-unwinding
Rust panic here, not evidence that a stack buffer was overrun.

The earlier Moderate label was provisional. Review of practical prerequisites
supports treating this as an ordinary correctness bug: an application must
partially drain output, reset an unfinished compressor, and reuse it in a way
that triggers the capacity assertion. Those operations are valid, but no
attacker-controlled route through a deployed application has been demonstrated.
Normal finish-then-reset drains the pending bytes and clears the cursor.
A custom gzip header is a deterministic witness, not necessarily a requirement
of the underlying stale-cursor defect; alternate failure routes have not been
independently demonstrated here.

Maintainers' treatment of B04 in [#594](https://github.com/trifectatechfoundation/zlib-rs/issues/594)
and [#595](https://github.com/trifectatechfoundation/zlib-rs/pull/595) informed this
more conservative assessment, but is not a maintainer ruling on B09.
The release-build abort remains real; security significance should be revisited
if a concrete downstream attacker-controlled trigger is identified.

### Affected code and cause

`zlib-rs\src\deflate\pending.rs`, `Pending::reset_keep`, originally assigned
`self.pending = 0` without resetting `self.out`. The entire file matched local
baseline `5dbef501d08c31190bedf07dae5d3d3a29149831` before repair.
`deflate::reset_keep` calls this method; `deflate::reset` calls `reset_keep`.
The C wrappers delegate directly to these paths.

After partially draining a pending buffer, `out` can be nonzero. Reset
discards the logical contents, but leaves `remaining()` equal to
`capacity - out` instead of reclaiming the full capacity. A subsequent valid
gzip-header write then fails the `Pending::extend` capacity assertion.
The panic reaches an `extern "C"` boundary and aborts instead of returning a
zlib status. The documented reset operation is intended to reuse initialized
compression state without reallocating it.

### Public reproduction

Use the new standalone regression file
`libz-rs-sys\tests\deflate_reset_pending.rs` on the pre-fix source:

1. Initialize gzip compression with level6, windowBits31, memLevel1 and strategy0.
   The pending allocation has512 bytes.
2. Set a valid gzip header with a600-byte extra field and supply511 output
   bytes, no input, and `Z_NO_FLUSH`.
3. Check `Z_OK`, `total_out == 511`, and public `deflatePending == (1,0)`.
   One pending byte remains with the cursor at511.
4. Call either reset entry point and check `Z_OK`, zero output accounting and
   public `deflatePending == (0,0)`.
5. Explicitly clear the custom header with `deflateSetHeader(strm,NULL)` to
   isolate this issue. Supply `ABCABC`,2048 bytes of valid output storage and
   `Z_FINISH`.
6. Observe the capacity assertion at the first three-byte gzip magic write
   and process abort. Only one byte appears available because the stale
   cursor was not reset.

Run each separately because the unfixed C-API panic aborts the test process:

```powershell
cargo +1.99.1 test -p libz-rs-sys --test deflate_reset_pending reset_reclaims_pending_capacity_after_partial_gzip_header -- --exact --nocapture
cargo +1.99.1 test -p libz-rs-sys --test deflate_reset_pending reset_keep_reclaims_pending_capacity_after_partial_gzip_header -- --exact --nocapture
```

Both original runs selected exactly one intended test and reproduced the
capacity assertion plus non-unwinding panic. Transcripts are retained in
session files `deflate-reset-pending-original-public.log` and
`deflate-reset-keep-pending-original-public.log`. All supplied pointers and
buffers are valid and live; this does not inject private state.

### Minimal fix and current status

Reset both metadata fields without changing the allocation or stored bytes:

```rust
pub fn reset_keep(&mut self) {
    self.pending = 0;
    self.out = 0;
}
```

This restores the empty-buffer invariant and full writable capacity.
Both public regressions pass after the one-line fix in debug and release,
including successful gzip roundtrip after reset. Public regression lint passes.
Full lifecycle/caller and raw-storage ownership proofs remain pending.
The subsequent actual metadata extraction and independent byte-segment
lemmas now qualify in the1165/0,184-binding snapshot05e4/d28d. Eighteen
selected Pending/encoder controls pass, including original-cursor-reset
reintroduction;209 source identities/3762 case hashes reconcile and the
paired controls preserve independent proof files. This is metadata-kernel
qualification, not a proof of the complete public reset lifecycle.
Both reset APIs also independently reproduce on the original baseline
export, without any verification changes:
`verus\target\pending-reset-main-e8693fd2d6344b3396a1db73b72e8c6d`.
Its `original-public.log`, `original-reset-keep-public.log` and
`reproduction.json` preserve the baseline evidence. Original main has no
`libz-rs-sys\tests` directory: create it before importing the standalone test.
Full frozen-source qualification and raw storage ownership remain open.
Applying only the cursor assignment to the original-main export makes both
public regressions pass in debug/release, independently of the verified twin.
The passing transcripts are `fixed-debug.log` and `fixed-release.log` in that
export's evidence directory.
Keep a main-based fix limited to the cursor assignment and these regressions;
do not carry the verification extraction, unrelated encoder changes or this
combined report. Published as a low-severity correctness issue
[#599](https://github.com/trifectatechfoundation/zlib-rs/issues/599) and fixing
PR [#600](https://github.com/trifectatechfoundation/zlib-rs/pull/600), from
`optiklab:fix/deflate-reset-pending-cursor` (commit `c81c703`).
No security advisory was submitted for B09.

Independent follow-up on upstream `0302596f84b38ea7d92e6e1266d620fba53cfad0`
reproduced both reset-path aborts on Linux x86-64 with Rust1.100.0 in debug and
release. The one-line repair and two public regressions pass in both profiles,
including gzip roundtrips; focused formatting and C-allocator Clippy/tests pass.
This fix is independent of Verus generation or full proof completion and can
land separately. The public issue and PR use this revised classification and
explicitly distinguish demonstrated process termination from unestablished
attacker reachability.

## Additional internal-state counterexample: full-width bit append

**Classification:** Low internal correctness defect; public reachability is
unestablished. This is separate from the numbered findings above and must not
be presented as another demonstrated public-input vulnerability.

The actual private `BitWriter::send_bits_overflow` in `zlib-rs\src\deflate.rs`
shifts `val >> (64 - bits_valid)` when the register is not already full.
With a clean empty register and `send_bits(value,64)`, both existing debug
width assertions pass, but the residual shift is64. The actual native method
panics in debug. In the exercised release build, appending `u64::MAX` emits
the first word but incorrectly retains `u64::MAX` with a zero bit count.
The expected residual is zero. This is an injected private-state witness,
not a public C or safe-Rust API reproducer.

The regression is
`zlib-rs\src\deflate\bit_overflow_tests.rs::bit_overflow_matches_wide_field_packing`.
On the pre-overflow-integration source, run:

```powershell
cargo +1.99.1 test -p zlib-rs --lib --features __internal-api deflate::bit_overflow_tests::bit_overflow_matches_wide_field_packing -- --exact --nocapture
cargo +1.99.1 test -p zlib-rs --lib --features __internal-api --release deflate::bit_overflow_tests::bit_overflow_matches_wide_field_packing -- --exact --nocapture
```

Each selected exactly one test and failed for the intended reason. Original
transcripts are retained in session files `encoder-overflow-original-debug.log`
and `encoder-overflow-original-release.log`. The earlier qualifiedbf1f snapshot
retains the original method body; the new test was attached before changing it.
The ordinary field/header/tree paths examined use narrower fields; no public
path producing a64-bit field has been established.

The bounded repair is to set the residual to zero when the old count is zero,
or use a checked right shift with zero fallback. The verified twin's shared
`bit_overflow::finish` handles this boundary explicitly and leaves the existing
pre-/post-Pending-write mutation order intact. Formal candidate checks pass4/0.
After integration, all41 encoder tests and both new tests in release and
`ZLIB_DEBUG` builds pass, as do the public priming regressions and lint/formats.
Fresh2548/d644 qualifies1138/0 with175 production bindings, eight expected
control outcomes and a complete192-input/1536-case-hash audit. Reintroducing
the original shift fails the intended Verus shift-safety obligation.
Do not open a security advisory on this witness alone.

## Suggested main-based PR split

B01, B02 and B07 have independent, minimal fixing PRs as listed above.
Retain the following scope boundaries for those PRs and the remaining work:

| PR | Changes to carry | Changes not to carry |
|---|---|---|
| CRC robustness (B01) | Zero-operand termination guard; focused zero/identity/generated-operator tests | Verus annotations, extracted CRC tables, unrelated CRC backend work |
| Sync alignment (B02) | The right-shift correction in main's existing reader and all-alignment regression | `sync_buffer.rs` extraction, proof modules |
| Primed fast-entry safety (B03) | Both sub-byte entry guards and cursor/accounting regressions | Header parser extraction, whole-reader rewrite |
| Empty sync input (B04) | The empty-slice branch in main's `sync` and buffered-marker regressions | Other reader adapters or the new phase dispatcher |
| Match position accounting (B07) | Two missing leaf-bit additions and `inflate_mark` public regressions | Payload-reader extraction, proof modules, unrelated API changes |
| Encoder priming masking (B08) | Mask main's empty-register assignment; two `deflate_prime` public regressions | Priming/bit-flush extraction, proof modules, unrelated CRC/encoder changes |
| Pending reset capacity (B09) | Reset `Pending::out` to zero; two `deflate_reset_pending` public regressions | Pending metadata proof extraction, unrelated encoder changes |
| Verification/refactor follow-up (B05/B06 included) | Same-source extraction, checked proofs, already-repaired adapters, unique-name harness and provenance checks | Reintroductions of any confirmed defect or claims of complete library verification |

B02 is already published separately. Keep B04 and its regression coverage out
of that public PR while private review is ongoing. The moderate-severity
fixes B03/B04 should proceed through the coordinated private workflow.

Do **not** cherry-pick whole current runtime files: they contain substantial
uncommitted proof/refactor work beyond the minimal bug fixes. The regression
files named above are also new files in the fork, not files assumed to exist
on main; copy only the relevant tests and imports into each new PR.

After the runtime PRs land, integrate their exact changes into the verification
branch before committing the proof work. Re-run affected native regressions,
use `cargo verus focus` for the changed proof modules/functions, and perform a
fresh source-bound acceptance/control audit at the settled integration point.
Old evidence is bound to its old hashes and must not be relabeled as evidence
for the merged source.

This document tracks findings, reporting status and minimal PR scopes.
Detailed historical proof results and remaining
trust/coverage boundaries are in [verification-results.md](verification-results.md)
and [verification-plan.md](verification-plan.md).
