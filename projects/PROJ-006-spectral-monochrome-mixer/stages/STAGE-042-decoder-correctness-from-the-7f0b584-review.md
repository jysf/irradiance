---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-042                     # stable, zero-padded, continuous across the repo
  status: active                    # proposed | active | shipped | cancelled | on_hold
  priority: high                    # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-006                      # parent project
repo:
  id: irradiance

created_at: 2026-12-01
shipped_at: null

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: "the mixer's inputs are only as right as the decoder under them: this stage fixes the reader and writer departures from TIFF 6.0, ITU-T T.81 and the DNG spec that an external review found at 7f0b584"  # one sentence; which part of project.value.thesis
  delivers: ["lossless-JPEG planes with restart intervals decode as T.81 says", "uncompressed packed rows whose bit width is not a whole byte decode with TIFF's per-row padding", "a pre-1.1 DNG's category-16 code is decoded by its own convention or refused, never silently mis-synchronised", "the public writer declares a DNGBackwardVersion no lower than any mandatory opcode it carries", "the package check inspects the archive it just built"]  # user-visible capabilities this stage delivers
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
  sessions: []                      # - tokens_total: N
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

- [x] SPEC-115 [S] — lossless-JPEG restart intervals predict from the interval's first row (finding 1; shipped on 2026-12-02). Design PR 427, build PR 428, verify PR 429; DEC-096 accepted; refuses intervals that are not whole rows; bumped DEVELOP_VERSION to 9 (the stage's one bump); 58.8M tokens, 43.66 USD against 45M
- [x] SPEC-116 [M] — uncompressed packed rows pad to a byte per TIFF 6.0 (finding 2; shipped on 2026-12-02). Design PR 432, build PR 433, verify PR 434; DEC-097 accepted; the continuous strip form is never valid; reuses PackedSizeMismatch and SPEC-115's DEVELOP_VERSION 9; no held file changes; 59.0M tokens, 42.57 USD against 70M
- [x] SPEC-117 [S] — a pre-1.1 DNG's category-16 code decodes by its own convention (finding 3; shipped on 2026-12-03). Design PR 437, build PR 438, verify PR 439; DEC-098 accepted: decode the pre-1.1 convention, chosen by `DNGVersion`; a versionless or malformed version follows T.81; no held file changes; rides DEVELOP_VERSION 9; 68.0M tokens, 47.75 USD against 50M
- [x] SPEC-118 [S] — the writer's versions cover every mandatory opcode (finding 4; shipped on 2026-12-03). Design PR 442, build PR 443, verify PR 444; DEC-099 accepted, amending DEC-075 item 3: `DNGBackwardVersion` covers every mandatory opcode in all three lists and `DNGVersion` at least that, a mandatory opcode newer than 1.7.1.0 is refused with the existing `UnsupportedOpcodeVersion`; only the Q2 Monochrom re-writes change, in one byte; no pixel, no `DEVELOP_VERSION` change; 48.6M tokens, 36.56 USD against 62M
- [x] PATCH-005 (not a spec; `just new-patch`) — the package check inspects the archive it built (finding 5; shipped on 2026-12-03). Patch PR 446, verify PR 447 (approved, notes N-1 to N-4 closed at ship); tooling only, no `src/` or pixel change; `cargo package --target-dir` into the run's own temp dir, five-scenario red-proof in CI; 16.2M tokens, 13.53 USD
- [x] SPEC-119 [S] — a reshaped lossless-JPEG strip decodes in TIFF order (finding 6; shipped on 2026-12-04). Design PR 450, build PR 451, verify PR 452 (approved, notes N-1 to N-5 closed at ship); DEC-100 accepted, amending DEC-047 rule 1: a strip binds its frame's sample count, so a frame with a different width, length or component count decodes in TIFF order as DNG 1.7.1 and Adobe's reader do; a reshaped tile is refused as the new `LjpegReshapedTileUnsupported` (`Unsupported`), its support the open signal `reshaped-ljpeg-tile-support` (FU-1, M to L); no held file changes, no `DEVELOP_VERSION` bump; 87.9M tokens, 58.85 USD against 60M

**Count:** 5 shipped / 0 active / 0 pending (plus PATCH-005, shipped)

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

*Filled in when status moves to shipped.*

- **Did we deliver the outcome in "What This Stage Is"?**
- **How many specs did it actually take?**
- **How many outlines survived unchanged?**
- **What changed between starting and shipping?**
- **Lessons that should update AGENTS.md, templates, or constraints?**
- **Signals dispositioned at this close?**
- **Should any spec-level reflections be promoted to stage-level lessons?**
