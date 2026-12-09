---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-096
  type: decision
  confidence: 0.9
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

created_at: 2026-12-02
supersedes: null
superseded_by: null
status: accepted                   # proposed by SPEC-115's design (2026-12-02); accepted at the SPEC-115 ship, 2026-12-02 (verify HANDOFF-232 approved it); jysf accepts by merging the ship PR
deciders: [claude, jysf]

affected_scope:
  - src/ljpeg.rs
  - src/lib.rs
  - examples/fuzz-seeds.rs
  - fuzz/seeds/ljpeg/

tags:
  - correctness
  - lossless-jpeg
  - stage-042
---

# DEC-096: A lossless-JPEG restart interval is whole MCU-rows, and its first row predicts from the left

## Decision

A SOF-3 scan whose restart interval `Ri` is not zero and not a whole multiple of the
MCUs in one MCU-row is refused at header parse with a new typed error,
`Error::LjpegRestartIntervalNotWholeRows`. Within an accepted interval, the
interval's first row predicts from the left (`Ra`), the same as the scan's first row,
for both the one- and two-component paths. `DEVELOP_VERSION` goes from `"8"` to `"9"`
in the same change.

## Context

An external review of `main` at 7f0b584 found that `reconstruct_window` and
`predict_component` choose the first-line predictor by the image row (`r == 0`).
STAGE-042 finding 1 records it. ITU-T T.81 (1992) says otherwise, on page 133:

- **H.1.2.1:** "The one-dimensional horizontal predictor (prediction sample Ra) is used
  for the first line of samples at the start of the scan and at the beginning of each
  restart interval."
- **H.1.1:** "For the lossless processes the restart interval shall be an integer
  multiple of the number of MCU in an MCU-row."
- **H.2.1:** "Restrictions on the restart interval are specified in H.1.1." This applies
  the H.1.1 restriction to decoders as well.
- **Table B.7** (B.2.4.4) gives the lossless `Ri` as `n × MCUR`.

So a conforming lossless stream's restart interval is always whole rows. The standard
defines no prediction for an interval that starts mid-row. The decoder must decide what
such a stream does.

SPEC-115's design probed this on 2026-12-02. Its two hand-encoded streams are built
from T.81 alone:

- a one-component 3×4 frame with predictor 2 and `Ri` of two rows;
- a two-component frame of 2 MCUs × 4 rows with predictor 7 and `Ri` of two rows.

On `main` 319051b, they decode to exactly the wrong values the absolute-row rule
predicts. Adobe's `dng_validate` 1.7.1 decodes both to the values derived by hand. The
probe also built a 3×2 predictor-2 stream with `Ri = 2`, which ends mid-row. The SDK
reports "Validation complete" and returns values that match neither reading; it does not
reset at the second interval. `main` decodes the same stream `Ok` with the absolute-row
rule. No reference behaviour exists for that case.

The corpus has 17 files, and 9 of them carry SOF-3 data: the three Pixels (192 tiles
each), the M Monochrom Typ 246, the M10, the M11, the Q3, the SL3 and the K-3 III DNG.
Every one of those streams has `Ri = 0`, so no held file's output changes.

## Alternatives Considered

- **Option A: keep the absolute-row rule for an interval that is not whole rows.**
  - What it is: fix whole-row intervals and leave the mid-row case decoding as today.
  - Why rejected: T.81 forbids such a stream, and no implementation agrees on one. The
    SDK and `main` give different pixels for it. Decoding it `Ok` is the silent wrong
    output this crate exists to avoid.
- **Option B: define a predictor for mid-row intervals.**
  - What it is: for example, `Ra` for the first `samples_per_line` samples after each
    restart.
  - Why rejected: it is invented. No standard text and no independent oracle exist to
    test it against, and no held or known file needs it.
- **Option C (chosen): refuse at header parse, and predict whole-row intervals per
  H.1.2.1.**
  - What it is: `parse_headers` refuses a nonzero `Ri` that is not a multiple of
    `samples_per_line`. `samples_per_line` is the MCUs per MCU-row for both `Nf = 1` and
    `Nf = 2`, because `H = V = 1` is enforced (`LjpegUnsupportedSampling`). Reconstruction
    then treats the first row of every interval as a first line.
  - Why selected: it is what the standard says, it has an independent oracle, and it
    fails loudly on the one case nobody can define.

## Consequences

- **Positive:**
  - Every conforming lossless-JPEG stream with restart intervals decodes as T.81 says,
    whatever its predictor.
  - The refusal runs before any sample is written, on the strip, tile and window paths
    alike.
- **Negative:**
  - A non-conforming stream that `main` decoded `Ok` is now refused. A real file of that
    kind would need its own spec. None is known, and no held file is one.
  - `DEVELOP_VERSION` moves for a change that alters no held file's develop.
- **Neutral:**
  - `Error` is `#[non_exhaustive]`, so the new variant is additive. Its `ErrorKind` is
    `Corrupt`, like `LjpegInvalidPointTransform`, because the stream breaks a T.81
    "shall".
  - This is STAGE-042's one `DEVELOP_VERSION` bump. Later pixel-changing specs in the
    stage ride on it, as the stage's Design Notes say, and the release stage ships it.
  - Predictor 1 cannot see the bug, because both readings use `Ra`. Every held SOF-3 file
    and most of the existing tests use predictor 1. Tests of this rule need a predictor
    from 2 to 7 and a fixture where left and above differ.

## Validation

- SPEC-115's hand-encoded fixtures turn red on `main` and green after the fix. The
  dense and window paths, for both component counts, decode to the values worked from
  T.81 and confirmed by the SDK.
- Each pre-registered mutant fails a named test.
- A non-whole-row stream is refused with the out buffer untouched.

Revisit if a real camera or converter file needs a mid-row restart interval. That file
would supply the oracle that Option B lacks.

`DEVELOP_VERSION` `"9"`: SPEC-115 corrects the first-row prediction of a lossless-JPEG
restart interval. The develop output changes only for a SOF-3 plane with a nonzero
restart interval and a predictor from 2 to 7. A stream whose interval is not whole rows
is now refused.

## Accepted at the SPEC-115 ship (2026-12-02)

Design PR 427, build PR 428 (merged as `c762ffc`), verify PR 429 (approved, merged as
`109d8cd`).

- **A zero-width frame is refused too.** `parse_frame_header` accepts `X = 0`. No `Ri`
  is a whole multiple of zero MCUs, so a zero-width frame with a nonzero `Ri` is refused
  as `LjpegRestartIntervalNotWholeRows { restart_interval, mcus_per_row: 0 }`, where
  `main` before SPEC-115 returned an empty `Ok`; with `Ri = 0` it still parses. This is
  consistent with H.1.1 and is pinned by `restart_interval_on_a_zero_width_frame` (the
  verify's F-1, its mutant V3).
- **Measured.** The verify's own T.81 encoder wrote 300 random streams (`Nf` 1 and 2,
  `P` 2 to 16, `Pt` 0 to 2, predictors 1 to 7, `Ri = kX`): the build decodes all 300,
  dense and windowed, and `main` differs on exactly the 146 the rule predicts. Adobe
  `dng_validate` 1.7.1 agrees on 58 of 58 restart-bearing streams. The 17 corpus files'
  unpack and develop digests are identical on `main` and the build.
- **The test-local reference decoders** now run on the hand-encoded fixtures S and T as
  well (`reference_decoders_follow_the_first_row_rule_on_restarts`, the verify's F-2).

## References

- Related specs: SPEC-115; SPEC-037 (reconstruction, restart), SPEC-046 (two
  components), SPEC-058 (windows), SPEC-070 (the buffered reader)
- Related decisions: DEC-035 (SOF-3 patent-clean), DEC-037 (two-component), DEC-047
  (frame shape binding), DEC-056 (windows), DEC-028 (`DEVELOP_VERSION`)
- External docs: ITU-T T.81 (1992) H.1.1, H.1.2.1, H.2.1, B.2.4.4 Table B.7, E.2.4
- Stage: STAGE-042 finding 1
