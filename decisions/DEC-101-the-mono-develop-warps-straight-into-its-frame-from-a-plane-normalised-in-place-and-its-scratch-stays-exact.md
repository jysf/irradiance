---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-101
  type: decision
  confidence: 0.85
  audience:
    - developer
    - agent

agent:
  id: claude-opus-5-5
  session_id: null

project:
  id: PROJ-006
repo:
  id: irradiance

created_at: 2026-12-04
supersedes: null
superseded_by: null
status: accepted                   # proposed by SPEC-120's design (2026-12-04); item 4 (the exact-length scratch) confirmed by the maintainer on 2026-12-04 ("Keep exact length"); accepted at the SPEC-120 ship, 2026-12-04 (verify HANDOFF-243 approved it); jysf accepts by merging the ship PR
deciders: [claude, jysf]

affected_scope:
  - src/develop.rs
  - src/warp.rs
  - tests/develop_scratch.rs
  - tests/develop_scratch_alloc.rs
  - tests/developed_mix.rs
  - tests/mono_fused_warp.rs

tags:
  - performance
  - memory
  - stage-041
  - api-contract
---

# DEC-101: the mono develop warps straight into its frame, from a plane normalised in place, and its scratch stays exact

## Decision

Four rules for the mono develop (`develop_into`, `develop_with_into` and
`develop_with_scratch_into` with `mono_mix: None`) when `OpcodeList3`'s `WarpRectilinear`,
lerped to `warp_alpha`, is not the identity. The first three are output-identical: no
operation, operand or order on any output value changes, so every byte is unchanged.

1. **The warp writes straight into `dst`.** The mono develop calls the developed mix's
   framed warp (`warp_framed_into`, `DEC-095` item 2) instead of `apply_warp_into` into a
   second `ActiveArea` buffer followed by `crop_and_orient_from_active_into`. It evaluates
   the warp, over the whole `ActiveArea`'s geometry and optical centre as today, only at
   the crop rectangle's pixels (`ActiveArea` coordinates `crop_origin + (x, y)`), and writes
   each to its oriented output slot through `output_coords_from_crop`'s map as an affine
   index walk. A pixel's warped value does not depend on which other pixels are evaluated or
   in what order, so `dst` is today's warp followed by today's gather. The second
   `ActiveArea` buffer and the gather pass go. This amends `DEC-095` item 2 ("the mono
   develop keeps its passes").
2. **The framed warp reads its source at a stride.** `warp_framed_into` takes the
   `ActiveArea` as a slice that starts at the `ActiveArea`'s top-left sample and a row
   stride: `aw` for a compacted `ActiveArea` buffer (the developed mix's `A1`, and the mono
   develop without the fix), the raw plane's width `W` for a plane-shaped buffer. The
   `RadialMap` reads its four taps at `y·stride + x` instead of `y·aw + x`; the taps are
   clamped into the `ActiveArea` (`bilinear_taps`), so it never reads outside it. The
   identity (never reached from the develop, which drops an identity warp) copies each crop
   pixel from the same view.
3. **With `FixBadPixelsConstant`, the plane copy is normalised in place.** The develop
   still copies the raw plane into scratch and applies the fix there (its 3×3
   neighbourhood may reach the border outside the `ActiveArea`, `DEC-060` §3). It then
   normalises each `ActiveArea` sample where it lies, by the same call on the same operands
   (`level(sample, raw_x, raw_y)`: the black at the photosite's raw coordinates, the white,
   the `GainMap`s), and the framed warp reads the plane at stride `W` from the `ActiveArea`'s
   top-left. Each sample is read and then written at one index, so the result does not
   depend on the order the rows are walked. The normalised `ActiveArea` buffer goes, and with
   it the dead-plane-copy reuse `DEC-060` §3 recorded.
4. **`scratch_len` shrinks, and the exact-length rule stays** (confirmed by the maintainer
   on 2026-12-04, "Keep exact length"). For the mono develop, with `P` the raw plane and
   `A` the
   `ActiveArea`:

   | fix | warp | layout | `scratch_len` (was) |
   |---|---|---|---|
   | no | no | none | 0 (0) |
   | yes | no | plane copy `[0, P)` | `P` (`P`) |
   | no | yes | normalised `ActiveArea` `[0, A)` | `A` (`2A`) |
   | yes | yes | plane copy, normalised in place, `[0, P)` | `P` (`P + A`) |

   So `scratch_len` is `P` with the fix and `A` with a warp alone; the warp no longer adds to
   it when the fix runs. `develop_with_scratch_into` still checks `scratch.len()` against it
   **exactly**, as `DEC-060` §1 decided for every buffer in the crate, and a 0.2.7 caller
   that stored `2A` or `P + A` gets `Error::DevelopScratchWrongLength { expected, actual }`
   with the new length, before any write. `develop_with_into` makes its one allocation of
   exactly `scratch_len` samples. The scratch forms still allocate nothing. The developed
   mix's `scratch_len` (`DEC-095`) does not change.

**The held files** (`scratch_len` at the default options; the probe in SPEC-120):

- With the fix and a warp, `P + A` to `P`: Leica Q2 and Q2 Monochrom 94,707,712 to
  47,443,968 samples (189.4 to 94.9 MB); Q3 and SL3 120,992,768 to 60,496,384 (242.0 to
  121.0 MB).
- With a warp alone, `2A` to `A`: Pixel 7 Pro 22,701,936 to 11,350,968; Pixel 3a 24,385,536
  to 12,192,768.
- Unchanged: every file without a warp (M11, M Monochrom, Typ 246, K-3 III Mono, Canon,
  Nikon, M10, Pixel 4a: 0), and every file at `warp_alpha` 0.

**What does not change.** Every output byte and pinned digest; `DEVELOP_VERSION` `"9"` and
`MONO_MIX_VERSION` `"1"`; every refusal, its order and the rule that nothing is written to
`dst` before it (a tangential or non-finite warp is refused by `radial_plan` inside the
framed warp, before its first write, as `apply_warp_into` refused it before its first
write); `apply_warp_into`'s signature, errors and behaviour (it stays public and is no
longer called by the develop); the developed mix; the colour develop; the sensor-geometry
entries.

## Context

STAGE-041's candidate line ("fuse the mono develop's warp into its gather", from SPEC-112's
Non-Goals) and the maintainer's decision of 2026-12-04 to take it, accepting that the
released `scratch_len` shrinks (a `CHANGELOG` "Changed" entry, shipped in 0.3.0). onyx, the
main consumer, has no objection: its DEC-129 sizes scratch from `scratch_len` on every
call and never stores a size.

The candidate line expected "about 121 MB and the gather's 185 to 212 ms on a 60 MP
frame". The design's probe found that the memory half does not follow from fusing alone:
**every held warped Leica (Q2, Q2 Monochrom, Q3, SL3) also carries
`FixBadPixelsConstant`**, so it is in the `P + A` case, where the warp output already
reuses the dead plane copy; dropping that output frees nothing. Only the Pixels (a warp
alone, `2A`) would shrink. Rule 3 (normalise in place) is what removes the `A`-sized
buffer on the Leicas, so it is part of this decision rather than a follow-up.

## Alternatives Considered

- **Fuse only (rules 1 and 2 without rule 3).** Removes the gather pass everywhere and `A`
  on the Pixels, but leaves the Leicas at `P + A`: about 120 ms faster on a Q3 and not one
  byte lighter, on the files onyx exports. Rejected: it misses the line's memory goal on
  every held Leica.
- **Normalise in place by compaction into the plane copy's first `A` samples** (a forward
  walk, `y·aw + x ≤ (top + y)·W + left + x`). The same scratch `P` and a stride of `aw`
  for the warp, but it is safe only in row order: a later row's writes can overwrite an
  earlier row's unread samples when rows run concurrently. Rejected, because the threaded
  develop (SPEC-121 candidate) will tile these passes by rows; rule 3 normalises each sample
  at its own index, which any tiling gives the same.
- **Copy only the `ActiveArea` and fix it there** (scratch `A` with the fix). Changes the
  fix's neighbourhood at the `ActiveArea`'s edge (the border is not copied), so it is not
  output-identical in general; and `P − A` is under 0.4 % of `P` on every held file.
  Rejected.
- **Keep `apply_warp_into` and write its output over the plane copy** (today's `P + A`
  layout, minus the gather only). The same as "fuse only" for memory. Rejected for the same
  reason.
- **Accept a scratch at least `scratch_len` long** (rule 4's alternative). A 0.2.7 caller
  that stored `2A` or `P + A` would keep working, and the develop would use the first
  `scratch_len` samples. Against it:
  - `DEC-060` §1 chose exact length so the scratch follows the rule every buffer in this
    crate follows (`src`, `dst`, the warp buffers), and it told callers to slice
    (`&mut buf[..len]`). "At least" would make the scratch the one exception, and an
    exception that hides a caller's mis-sized buffer (another file's, another options
    value's) behind a silent success.
  - It is one-way. Relaxing a check is compatible; tightening it again later is a breaking
    change, so "at least" is permanent once released.
  - The cost of keeping exact is small and loud: a typed `CallerError` that carries the
    length to use, on the first call, never a wrong image. `DEC-060` §2 and the
    `scratch_len` docs already say "ask for it rather than hard-coding it", and the one
    known consumer does.
  - The developed mix's `scratch_len` changed twice under the exact rule (`DEC-094`,
    `DEC-095`), unreleased; 0.3.0 will publish both changes together under one rule.
  - For it: the only failure exact length adds is a caller who ignored the documented
    advice, and 0.x semver allows the behaviour change in 0.3.0 either way.

  **Recommended, and confirmed by the maintainer on 2026-12-04 ("Keep exact length"):
  keep the exact length.** Had "at least" been chosen, the change would have been small (`scratch.len() < needed` refused, `&mut scratch[..needed]` passed on),
  applied to the mix's scratch too (one rule for one parameter), with `DEC-060` §1 amended.

## Consequences

- **Positive:** the warped mono develop drops one `A`-sized buffer and one `A`-sized pass.
  On the Q3 and SL3 about 121 MB less scratch, on the Q2 and Q2 Monochrom about 95 MB, on
  the Pixel 7 Pro about 23 MB. The design's prototype measured the mono `develop` peak at
  0.786x to 0.798x of `reports/perf/spec-112-verify.toml` on the warped bodies (Q3 577 to
  456 MB) and its time at 0.634x to 0.654x of `main` on the warped Leicas (Q3 625 to
  407 ms) and 0.874x on the Pixel 7 Pro, on five alternating rounds; the developed mix and
  the unwarped M11 within 0.98x to 1.04x. Every corpus digest and refusal identical. Both remaining passes (normalise, framed warp) are per-sample or
  per-output-pixel, so the threaded develop can tile them by rows.
- **Negative:** `scratch_len` for a released entry changes, and a caller that stored a
  0.2.7 length gets `DevelopScratchWrongLength` until it asks again. A second normalise
  loop (in place) sits beside the compacting one; both call the same per-sample closure.
  `warp_framed_into` gains a stride parameter.
- **Neutral:** the unwarped develops, the developed mix and every file without a warp do
  not move.

## Accepted at the SPEC-120 ship (2026-12-04)

Design PR 455 (merged as `23234b5`), build PR 456 (merged as `bbd40d9`), verify PR 457
(approved, merged into the build and on `main` at `57304b9`).

- **The build's two departures stand.** `crop_and_orient_from_active_into` is now
  test-only: its one remaining caller is the framed warp's test oracle, and keeping it in
  the library would trip `dead_code`. `warp_framed_into` keeps an unused `out_height`
  parameter so the design's call shape and the tests' calls hold; dropping it is a later
  tidy, not part of this record.
- **Tileable by rows, with two notes for the threaded develop.** The in-place normalise
  reads and writes each sample at one index with no carried state, and the framed walk
  carries nothing between crop rows but the map's row. But the warp's taps can reach any
  `ActiveArea` row, so the normalise must finish before any warp band starts; and under
  orientations 5 to 8 a band of crop rows is a band of output columns, so banding `dst` by
  output rows means banding crop columns there (legal, since each pixel's value is
  independent).
- **Two tests the verify added.** V-1 (the in-place normalise at the edges, under a
  reverse one-row tiling) and V-2 (a short view and overflowing strides into the framed
  warp's identity arm); 12 own mutants, every one red. One `CHANGELOG` correction (V-3):
  the old lengths have been released since 0.2.2, not 0.2.7.
- **Measured.** A main-versus-branch sweep of 1,984 lines a side at the build and again at
  the verify: every digest (1,004), refusal (324) and mix line identical, 96 `SCRATCHLEN`
  lines changed, each by rule 4. Five alternating rounds against `main`'s binary at the
  verify, equal-length links: the mono `develop` 0.642x to 0.672x on the warped Leicas
  (Q3 about 600 to 400 ms, ranges disjoint) and 0.869x on the Pixel 7 Pro; the unwarped
  M11 noise at 0.993x to 1.007x around a null of 1.001x; the developed mix 0.988x to
  1.028x. Peaks 0.786x to 0.798x of `reports/perf/spec-112-verify.toml` on the warped bodies
  (Q3 577.1 to 456.1 MB), M11 1.000x.

## Amends

Recorded at the SPEC-120 ship (2026-12-04), as amendment lines in the earlier records
(written there in italics):

- `DEC-060` §3: the layout table becomes rule 4's (`A` with a warp alone, `P` with the fix
  and a warp); the dead-plane-copy reuse goes. §1 (exact length) is reaffirmed (the maintainer
  confirmed it on 2026-12-04). §4's "peak develop memory `P + A`" becomes `P` (`A` with a warp alone).
- `DEC-095` item 2: "the mono develop keeps its passes" no longer holds; the mono develop
  runs the same framed warp. Its "What does not change" line about the mono develop's
  `scratch_len` is superseded by rule 4.
