---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-042                     # stable, zero-padded, continuous across the repo
  status: shipped                   # proposed | active | shipped | cancelled | on_hold
  priority: high                    # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-006                      # parent project
repo:
  id: irradiance

created_at: 2026-12-01
shipped_at: 2026-12-04

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: "the mixer's inputs are only as right as the decoder under them: this stage fixes the reader and writer departures from TIFF 6.0, ITU-T T.81 and the DNG spec that an external review found at 7f0b584"  # one sentence; which part of project.value.thesis
  delivers: ["lossless-JPEG planes with restart intervals decode as T.81 says", "uncompressed packed rows whose bit width is not a whole byte decode with TIFF's per-row padding", "a pre-1.1 DNG's category-16 code is decoded by its own convention or refused, never silently mis-synchronised", "the public writer declares a DNGBackwardVersion no lower than any mandatory opcode it carries", "the package check inspects the archive it just built", "a lossless-JPEG strip whose frame has the strip's sample count in another shape decodes in TIFF order; a reshaped tile is refused with a typed error (SPEC-119)", "Confirmed at close (2026-12-04): all six findings fixed or refused typed, no held file's decoded output changed, DEVELOP_VERSION 9 unreleased"]  # user-visible capabilities this stage delivers
  explicitly_does_not: ["change any held file's output unless that file hits one of the findings (each spec checks the corpus and says)", "touch PROJ-007's colour writer files or stages", "release (the pixel-changing fixes ship in PROJ-006's release stage with the DEVELOP_VERSION bump)", "support reshaped JPEG frames unless its spec's design decides to (finding 6 is a refusal today, not wrong output)"]  # what this stage is NOT trying to do

# Orchestration cost — the spend that has no spec to attach to (roadmap:
# orchestration + framing cost attribution). Framing a stage, deciding the spec
# breakdown, and cross-spec steering all happen BEFORE/BETWEEN specs, so today
# they are invisible and recorded cost is systematically under-counted.
#
# THE ORCHESTRATOR FILLS THIS — not the human. At stage close, read your own
# session total (`/cost` in Claude Code; the `usage` object via API) and append
# one entry. Stage grain ONLY: do not try to split orchestration across specs —
# that is a division you cannot observe, so any per-spec number is invented.
# ⚠ GATED since PATCH-002 (DEC-022 amends DEC-013 §5, which said warn-only).
# `just cost-audit` FAILS if a stage with status: shipped has no real entry
# here. "A null here is honest; a guess is not" still stands — if a stage's
# orchestration genuinely has no observable split, add it to
# STAGE_ORCH_COST_GRANDFATHERED by name rather than inventing a figure.
orchestration_cost:
  sessions:
    - tokens_total: 56612386
      estimated_usd: 45.34
      recorded_at: 2026-12-04
      notes: "The PROJ-006 orchestrator session, transcript 72d7e11e-3540-4b4a-aa95-e6918d07d862.jsonl, from 2026-12-02T03:20:29Z (the maintainer pasting the 7f0b584 review, where this stage's framing began; PR 422 merged 03:59Z) to 2026-12-04T15:58:04Z, the last message before this close started. Deduped by message.id (largest output_tokens), 336 message.ids, all claude-opus-5-5, no subagents, priced at 5 / 25 USD per million with cache reads 0.1x and 1-hour writes 2x (no 5-minute writes): input 914 + cache-creation 1,311,929 + cache-read 55,113,014 + output 186,529. Covers the framing, dispatching and recording every cycle of SPEC-115 to SPEC-119 and PATCH-005, relaying the maintainer's design answers, and 25 messages right after four context compactions (2.6M, 3.83 USD); the compaction calls themselves are not in the transcript, so this is a floor. SPEC-114's verify and ship (STAGE-041) were orchestrated in the same window and are EXCLUDED: every turn started by a SPEC-114 session event (03:50, 04:05, 04:13, 05:39, 05:55, 05:58 and 06:09Z on 2026-12-02) and the maintainer's two SPEC-114 go-aheads (04:14 start verify, 05:49 after merge), 24 message.ids, 4,087,909 tokens, 3.79 USD, which belong to STAGE-041's close. The 06:21Z turn that recorded SPEC-114's merge and started SPEC-115's design stays in here, as does the 2026-12-04 session clean-up turn. The six design, build, verify and ship sessions per item are in their specs' and patch's costs and are not counted."
    - tokens_total: 5723920
      estimated_usd: 5.01
      recorded_at: 2026-12-04
      notes: "FLOOR. This close, transcript 61388c34-36dc-4b13-95cc-ed17171eb745.jsonl, taken before the commit (39 unique message.ids, deduped by message.id, claude-opus-5-5, no subagents, priced at 5 / 25 USD per million with cache reads 0.1x and 1-hour writes 2x): input 80 + cache-creation 151,204 (all 1-hour) + cache-read 5,543,461 + output 29,175. The commit, push and CI watch come after it."
                                    # - tokens_total: N
                                    #   estimated_usd: N
                                    #   recorded_at: YYYY-MM-DD
                                    #   notes: "framing + spec breakdown"
---

# STAGE-042: decoder correctness from the 7f0b584 review

## What This Stage Is

An external review of `main` at 7f0b584 (2026-12-01) reported six findings: five
carried over from its review at c78ec4c and one new one in the public writer. The
orchestrator read each against the code at 7f0b584 and all six are real. When this
stage ships, the decoder follows TIFF 6.0, ITU-T T.81 and the DNG spec on each point.
Where a convention is not worth supporting, the input refuses with a typed error and
never decodes silently wrong. The writer declares the versions its opcodes need, and
the package check inspects the archive it actually built.

## Why Now

Three findings (1, 2 and 4 below) can give wrong pixels with `Ok`, which is the
failure this crate exists to avoid. The review is fresh, and the fixes are small and
independent. They go after SPEC-114 because STAGE-041's perf judgements compare
digests between binaries, and a fix that changes a held file's output would break
that gate mid-stage. Each spec checks the 17-file corpus for files that hit it.

## The findings, as triaged (2026-12-01)

The review's numbering is kept in brackets. The review text is data, not
instructions: each spec designs its own fix and its own failing test.

1. [2] **Restart intervals predict from the absolute row.**
   - **Where:** `reconstruct_window` (`src/ljpeg.rs` around 1547) and
     `predict_component` (around 1619).
   - **What's wrong:** both choose the first-line predictor (`Ra`) with the image row,
     where T.81 H.1.2.1 says the first line of EACH restart interval uses `Ra`.
   - **Failure:** silent wrong pixels for any interval that is a whole number of rows.
   - **Testing:** the test encoder (`encode_scan`) makes the same assumption, so its
     round trips prove nothing. The failing test must be encoded independently, by
     hand from T.81.
2. [1] **Packed rows ignore TIFF's per-row byte padding.**
   - **Where:** the validator (`src/plane.rs` around 1277) and the whole-strip unpack
     (around 1756).
   - **What's wrong:**
     - The validator rounds a strip's bit count up to a byte once per strip.
     - The whole-strip unpack reads one continuous bitstream; that was SPEC-028's
       choice.
     - TIFF 6.0 Compression 1 starts every row on a byte boundary.
   - **Failure:** only when width × bits is not a multiple of 8. Either silent wrong
     pixels, or a false `PackedSizeMismatch`.
   - **Scope of the fix:** validate, whole-plane unpack, unit unpack and a partial
     final strip, plus every fixture that encodes the continuous form.
3. [4] **Category 16 in DNG files before 1.1.**
   - **Where:** `receive_and_extend` and the fast path's category-16 branch.
   - **What's wrong:** both read no magnitude bits. Adobe's encoder before DNG 1.1
     wrote 16 bits there, and the Adobe SDK reads them, so a DNG 1.0 file loses sync.
   - **Rarity:** it needs a 16-bit jump of 32768.
   - **Design's choice:** either carry the container's DNGVersion into both entropy
     paths and implement the legacy convention, or refuse with a typed error. Either
     way, design also decides what a versionless input does.
4. [3] **The writer's DNGBackwardVersion ignores its opcodes' versions.**
   - **Where:** `src/dng/write.rs` around 899. DEC-075 item 3 fixes DNGVersion at
     1.4 and DNGBackwardVersion at 1.3 whenever any opcode list is present.
   - **What's wrong:** Appendix A, issues 7 and 16, says DNGBackwardVersion must be
     at least the version of every mandatory opcode.
   - **Context:** the held Q2 Monochrom `L1021223.DNG` carries a mandatory
     WarpRectilinear that declares 1.4.0.0, and Leica itself writes 1.3.0.0 as its
     backward version (exiftool, 2026-12-01). So the writer copies the camera.
   - **The real hole:** a mandatory WarpRectilinear2 that needs 1.6 is accepted under
     DNGVersion 1.4.
   - **Fix:** read the opcode headers in all three lists. Then either raise both
     versions as far as the writer supports, or refuse with a typed error. Amend
     DEC-075 item 3.
   - **Pixels:** this changes no pixels, only the written tags.
   - **Coordination:** PROJ-007's colour writer builds on this file, so check its
     open branches before the build. This stage does not edit PROJ-007's files.
5. [6] **`scripts/package-targets-check.sh` hard-codes `$ROOT/target`.**
   - **What's wrong:** with `CARGO_TARGET_DIR` set elsewhere, it reports a missing
     archive, or inspects a stale archive of the same version.
   - **Fix:** package into, and inspect, one directory per invocation. Keep the
     positive control and the deliberate-fault check.
   - **Size:** tooling only, so a patch, not a spec.
6. [5] **A JPEG frame whose shape differs from its strip or tile is refused.**
   - **What's wrong:** DEC-047's shape binding refuses a frame whose width or height
     differs from the strip's even when the sample counts match. DNG's Compression
     section allows that.
   - **Failure:** a typed refusal (`LjpegPlaneShapeMismatch`), never wrong output.
   - **Design's choice:** support it by reconstructing in JPEG coordinates and placing
     the samples in TIFF order (amending DEC-047), or keep the refusal and document
     it. Last in the order. It could move out of the stage if no real file needs it.

The review's seventh item, the empty scalar tag, is resolved by STAGE-029 and is not
reopened.

## Success Criteria

- Each finding has a failing test that does not use the decoder or its test encoder
  for its expected values. The test is red on 7f0b584 and green after the fix.
- No held file's output changes unless its spec shows that the file hits the finding.
  Where output changes, `DEVELOP_VERSION` and the CHANGELOG say so.
- DEC-075 item 3, SPEC-028's packing choice and, if finding 6 is supported, DEC-047
  are amended, not contradicted.
- Every gate in `just test` and CI stays green, with the corpus count stated in each
  handback.

## Scope

### In scope
- The six findings above: one spec per finding, except the package-check patch.
- Independent fixtures, built small and licence-clean in the tests. No `-PB` file and
  no pixels derived from one.

### Explicitly out of scope
- The release. The pixel-changing fixes ship in PROJ-006's release stage.
- PROJ-007's writer files and stages.
- Any other review item, and any STAGE-041 performance work.

## Spec Backlog

Ordered by risk of silent wrong output, then by size.

- [x] SPEC-115 [S] — lossless-JPEG restart intervals predict from the interval's first row (finding 1; shipped on 2026-12-02). Design PR 427, build PR 428, verify PR 429, ship PR 431; DEC-096 accepted; refuses intervals that are not whole rows; bumped DEVELOP_VERSION to 9 (the stage's one bump); 58.8M tokens, 43.66 USD against 45M
- [x] SPEC-116 [M] — uncompressed packed rows pad to a byte per TIFF 6.0 (finding 2; shipped on 2026-12-02). Design PR 432, build PR 433, verify PR 434, ship PR 436; DEC-097 accepted; the continuous strip form is never valid; reuses PackedSizeMismatch and SPEC-115's DEVELOP_VERSION 9; no held file changes; 59.0M tokens, 42.57 USD against 70M
- [x] SPEC-117 [S] — a pre-1.1 DNG's category-16 code decodes by its own convention (finding 3; shipped on 2026-12-03). Design PR 437, build PR 438, verify PR 439, ship PR 441; DEC-098 accepted: decode the pre-1.1 convention, chosen by `DNGVersion`; a versionless or malformed version follows T.81; no held file changes; rides DEVELOP_VERSION 9; 68.0M tokens, 47.75 USD against 50M
- [x] SPEC-118 [S] — the writer's versions cover every mandatory opcode (finding 4; shipped on 2026-12-03). Design PR 442, build PR 443, verify PR 444, ship PR 445; DEC-099 accepted, amending DEC-075 item 3: `DNGBackwardVersion` covers every mandatory opcode in all three lists and `DNGVersion` at least that, a mandatory opcode newer than 1.7.1.0 is refused with the existing `UnsupportedOpcodeVersion`; only the Q2 Monochrom re-writes change, in one byte; no pixel, no `DEVELOP_VERSION` change; 48.6M tokens, 36.56 USD against 62M
- [x] PATCH-005 (not a spec; `just new-patch`) — the package check inspects the archive it built (finding 5; shipped on 2026-12-03). Patch PR 446, verify PR 447 (approved, notes N-1 to N-4 closed at ship), ship PR 449; tooling only, no `src/` or pixel change; `cargo package --target-dir` into the run's own temp dir, five-scenario red-proof in CI; 16.2M tokens, 13.53 USD
- [x] SPEC-119 [S] — a reshaped lossless-JPEG strip decodes in TIFF order (finding 6; shipped on 2026-12-04). Design PR 450, build PR 451, verify PR 452 (approved, notes N-1 to N-5 closed at ship), ship PR 453; DEC-100 accepted, amending DEC-047 rule 1: a strip binds its frame's sample count, so a frame with a different width, length or component count decodes in TIFF order as DNG 1.7.1 and Adobe's reader do; a reshaped tile is refused as the new `LjpegReshapedTileUnsupported` (`Unsupported`), its support the open signal `reshaped-ljpeg-tile-support` (FU-1, M to L); no held file changes, no `DEVELOP_VERSION` bump; 87.9M tokens, 58.85 USD against 60M

**Count:** 5 shipped / 0 active / 0 pending (plus PATCH-005, shipped). **Closed 2026-12-04** (this close PR; the maintainer merges it).

## Design Notes

- Each spec's design reproduces its finding before writing anything else. The review's
  probes on its own machine are not relied on.
- The expected values come from the standard, worked by hand, or from a
  differently-built oracle. They never come from the decoder under test or from
  `encode_scan`.
- `DEVELOP_VERSION`: one bump for the stage's pixel-changing specs, made in the first
  of them that changes any output. A spec whose fix changes no held file's output
  still says whether it needs the bump.

## Dependencies

### Depends on
- SPEC-114 shipped, so STAGE-041's digest-gated timings are not disturbed.

### Enables
- PROJ-006's release stage (0.3.0) ships a decoder that has cleared this review.

## Stage-Level Reflection

*Filled in at the close, 2026-12-04, from the five specs' and the patch's reflections.*

- **Did we deliver the outcome in "What This Stage Is"?** Yes. All six findings of the
  7f0b584 review are fixed or refused with a typed error, and none decodes silently wrong.
  - SPEC-115 (DEC-096): a restart interval predicts from its own first row as T.81 H.1.2.1
    says. A mid-row interval is refused as `Corrupt`. The verify's own T.81 oracle agreed on
    300 of 300 random streams and `dng_validate` on 58 of 58.
  - SPEC-116 (DEC-097): packed rows pad to a byte as TIFF 6.0 says. 2,795 random planes
    decode correctly where 232 were silently wrong and 605 falsely refused, and
    `dng_validate` agrees on 36 of 36.
  - SPEC-117 (DEC-098): a pre-1.1 DNG's category-16 code decodes by Adobe's convention,
    chosen by `DNGVersion`. A versionless or malformed version follows T.81.
  - SPEC-118 (DEC-099, amending DEC-075 item 3): the writer's two version tags cover every
    mandatory opcode in all three lists, and an opcode newer than 1.7.1.0 is refused. 9,000
    random writes matched an independent oracle.
  - PATCH-005: the package check builds and inspects its own archive, whatever the target
    directory.
  - SPEC-119 (DEC-100, amending DEC-047 rule 1): a reshaped strip decodes in TIFF order,
    matching `dng_validate` on 14 hand frames. A reshaped tile is refused as
    `LjpegReshapedTileUnsupported`.

  Against the Success Criteria:
  - Every finding has a failing test whose expected values come from the standard or a
    hand-built oracle, red on main and green after the fix.
  - No held file's output changed (17 of 17 corpus digests on each decoder spec). Only the
    Q2 Monochrom re-writes changed, by one version byte (SPEC-118).
  - `DEVELOP_VERSION` was bumped once, to 9, in SPEC-115, and the CHANGELOG says so.
  - DEC-075 item 3, SPEC-028's packing choice (by DEC-097) and DEC-047 are amended, not
    contradicted.

  Nothing in `explicitly_does_not` shipped: no release, no PROJ-007 file touched, and
  reshaped tiles stay a refusal.
- **How many specs did it actually take?** 5 specs and 1 patch, as framed.
  - Specs: 322.2M tokens and $229.39, against 287M estimated (SPEC-115 58.8M/$43.66,
    SPEC-116 59.0M/$42.57, SPEC-117 68.0M/$47.75, SPEC-118 48.6M/$36.56, SPEC-119
    87.9M/$58.85).
  - PATCH-005: 16.2M and $13.53.
  - Orchestration: as recorded above (the orchestrator 56.6M/$45.34, a floor; this close
    5.7M/$5.01, a floor; 62.3M and $50.35 in all).
  - Stage total: 400.7M tokens and $293.27 (specs 322.2M/$229.39, patch 16.2M/$13.53, orchestration 62.3M/$50.35).
  - SPEC-117's `totals` block read 60.0M/$41.43, written before its ship re-summed the
    cycles. This close corrected it to the sessions' sum (signal
    `spec-cost-totals-not-checked-against-sessions`).
- **How many outlines survived unchanged?** 5 of 6. The frame (PR 422) wrote one outline
  per finding in this file.
  - Findings 1 to 5 shipped as framed. Each design picked one of the options the frame
    left open (decode the legacy convention for finding 3, raise and refuse for finding 4).
  - Finding 6 narrowed. The frame offered "support or keep the refusal". The design found a
    third answer: support strips, which Adobe's reader and DNG 1.7.1 decode, and refuse
    tiles, which need real work. The maintainer moved tile support to a Q2 follow-up.
- **What changed between starting and shipping?** Little in scope; the cost of each fix
  did. Every decoder fix needed hand-encoded fixtures and an SDK cross-check, because the
  crate's own encoders shared the bug. So each spec cost about 60M whatever its size
  letter. Finding 6 split into strips (done) and tiles (deferred).
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - No AGENTS.md, template or constraint change landed at this close.
  - The main lesson: findings 1, 2 and 3 hid because the test encoders (`encode_lj92` and
    `encode_scan`, the test packers) wrote the reader's own rule. Every round trip agreed
    with itself, and hand-encoded fixtures found each bug at once.
    - This is a recurrence of the codified `shared-path-oracle-tautology` (AGENTS.md
      rule 5). The rule governs new oracles, but these encoders predate it.
    - Proposed for the maintainer: a one-off audit of the remaining test encoders and
      writers for any rule they share with the reader, as a patch or small spec before
      the release.
    - Proposed for `projects/_templates/spec.md` Failing Tests: a new or changed decoder
      rule carries at least one fixture whose bytes no code in the crate produced.
  - Proposed for the maintainer, from SPEC-118: when a rule compares packed versions,
    pre-register a byte-order mutant. The 17 designed mutants missed it, and only the
    verify's random oracle caught it.
  - Proposed, not codified: `just cost-audit` checks that totals equal the sum of the
    sessions (new signal, N=1), and `just handback-sync` takes a patch ID (accepted for
    the hygiene patch).
- **Signals dispositioned at this close?** All open or `watch` stage-close signals were
  walked, and `last_touched` was bumped to 2026-12-04. The exceptions are the two
  STAGE-041 performance signals, `worktree-path-length-biases-a-cross-binary-timing` and
  `single-sweep-sanity-bound-trips-on-load`, which STAGE-041's own close owns and which
  were not touched here.
  - Kept open as the Q2 follow-up FU-1, size M to L: `reshaped-ljpeg-tile-support`. The
    PROJ-006 orchestrator frames it after the release stage. It moves to project-close.
  - Kept open, owned by PROJ-007's orchestrator: `spec-102-pins-stale-after-dec-099`. It
    concerns PROJ-007 files only, and none was edited. It moves to project-close.
  - Accepted for the pre-release hygiene patch: `handback-sync-does-not-take-a-patch`,
    beside `fuzz-targets-without-a-ci-smoke-job`. It moves to project-close.
  - Done: `unexercised-sof3-paths-garble-silently`. SPEC-115 settled the restart axis
    against an independent oracle, and subsampling has been refused at parse since
    DEC-047.
  - Stays `watch` at N=2: `token-estimate-undershoots-corpus-probing-specs`. The five
    specs ran at 0.78x to 1.46x of their four-cycle estimates, none several-fold.
  - Stays `watch`, no second instance: `dng-validate-does-not-check-backward-version-against-opcodes`.
  - Codified, recurrence recorded (three instances): `shared-path-oracle-tautology`.
  - New, `watch`: `spec-cost-totals-not-checked-against-sessions`.
  - Still `watch`, no new instance (14): `a-fix-inherits-the-precondition-of-the-thing-it-fixes`,
    `probe-the-hard-assumption-at-frame-time`, `patent-check-named-algorithms-at-frame`,
    `saturating-as-cast-masks-explicit-clamp-in-quantize-tests`,
    `confirm-pr-head-advanced-before-treating-pushed-commit-as-merged`,
    `hostile-fixture-shadowed-by-an-earlier-guard`, `closed-form-numeric-needs-extreme-magnitude-fixtures`,
    `analytic-oracle-premise-must-survive-rounding`, `parallel-tests-share-a-global-counter`,
    `spec-must-carry-what-the-probe-number-depended-on`,
    `a-faster-test-lane-can-blind-tests-that-measure-the-compiler`,
    `red-first-covers-only-the-integration-suite`, `preflight-tool-lists-are-hand-written`
    and `fuzz-red-proof-copies-files-a-target-includes`.
  - Project-close, not decided here: `mono-writer-colour-rewrites-fail-dng-validate`
    (information for PROJ-007).
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - SPEC-115, SPEC-116 and SPEC-117's "the bug hid because the test encoder wrote the
    reader's rule" is promoted, as the recurrence and the audit proposal above.
  - SPEC-116's "read an external oracle's refusal as closely as its agreement" (an SDK
    end-of-file overrun was first read as the SDK refusing the form) and SPEC-117's "read
    the oracle's tag parser, not only its decoder" are one shape: an oracle's verdict
    depends on parts of it the design did not read. Each is N=1, below the bar, so neither
    is codified.
  - SPEC-119's "a message test's needles carry the phrase around each number" and "put a
    tile-level rule's cases in every tile position" are local, N=1.
  - Follow-ups for the project: reshaped-tile support (FU-1, Q2), SPEC-117's
    two-component legacy strip test (optional), and SPEC-116's possible lift of the
    tile-row refusal (no file needs it). The pixel fixes ship with `DEVELOP_VERSION` 9 in
    PROJ-006's release stage.
