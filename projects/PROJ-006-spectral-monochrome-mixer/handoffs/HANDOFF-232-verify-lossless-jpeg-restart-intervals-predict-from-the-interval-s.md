---
# Maps to ContextCore handoff.* semantic conventions.
#
# ONE handoff per delegated CYCLE. With build and verify running on different
# agents you get TWO handoffs per spec (HANDOFF-N build, HANDOFF-M verify) —
# `handoff.cycle` is what distinguishes them.
#
# The `handback:` block below is the RETURN path and it is not optional: it is
# how cost gets into the spec without the orchestrator hand-counting anything.
# `just handback-sync SPEC-NNN` reads it and appends the cost session for you.
# Rationale + the full contract: docs/decisions/DEC-013-delegated-cost-handback.md

handoff:
  id: HANDOFF-232
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-02
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-115

project:
  id: PROJ-006
  stage: STAGE-042
repo:
  id: irradiance

# ── THE HANDBACK ────────────────────────────────────────────────────────────
# Filled in by the EXECUTING AGENT before it reports done. This is a required
# part of completing the handoff, not a courtesy.
#
# `tokens_total` is the one field the cost gate reads. Report the REAL number,
# and say in `basis` how you got it:
#   Claude Code   → your session transcript, measured per docs/cost-tracking.md
#                   "Measuring a cycle": count each message.id once, take its
#                   largest output_tokens, include subagents/ (basis: transcript).
#                   Summing every line over-counts ~2×. `/cost` in the desktop
#                   Code tab reports context size, not spend.
#   API           → the `usage` objects, summed (basis: api-usage)
#   another agent → whatever your harness reports as total tokens
# If your platform genuinely exposes NO token count, set tokens_total: null AND
# write why in `notes` — then set `cost.metering_source: none` in
# .repo-context.yaml so the gate stops asking. Do not invent a number.
handback:
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 13565987           # REAL combined count — what cost-audit reads
  estimated_usd: 9.73              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 15
  branch: verify/spec-115-restart-first-row
  pr: null
  completed_at: 2026-12-02         # YYYY-MM-DD
  notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript fb05214f-bc21-458d-944a-cc6f2c955f17.jsonl (72 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 154 + cache-creation 188,911 (all 1-hour) + cache-read 13,329,806 + output 47,116, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp plus the commit. The PR and CI wait come after." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-232: Lossless-JPEG restart intervals predict from the interval's first row

## Delegation Summary

`claude-opus-5` (acting as architect, the PROJ-006 orchestrator) hands `SPEC-115`
to a cold `claude-opus-5-5` session (acting as verifier) for the **`verify`** cycle of the
build in PR 428 (`fix/spec-115-restart-first-row` at 360469c, HANDOFF-231's handback).

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-042-decoder-correctness-from-the-7f0b584-review.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-115-lossless-jpeg-restart-intervals-predict-from-the-interval-s.md`, judged as designed (PR 427) with the maintainer's two YES answers.
- **Build handback:** `HANDOFF-231` (red-first, ten pre-registered mutants, 17/17 corpus, fuzz runs).
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `DEC-096` (proposed by the design, accepted at ship): whole-row intervals only, refused at `parse_headers` as `Corrupt`; the interval's first row predicts from `Ra`; `DEVELOP_VERSION` `"9"`.
- `DEC-051`: every `Error` variant is classified and counted in `tests/error_kind.rs`.
- `DEC-028`: `DEVELOP_VERSION` moves with any develop-output change.

### Constraints that apply

- `no-panics-on-untrusted-input`, `oracle-must-be-shown-red`, `test-before-implementation`, `one-spec-per-pr`.
- The `-PB` Q3, M11 and SL3 carry no licence: no digest or pixel from them is committed.
- Adobe `dng_validate` is a local oracle only: never vendored, never in CI or a test.

### Prior related work

- `HANDOFF-231`: the build. `PR 428`: https://github.com/jysf/irradiance/pull/428
- `SPEC-114` verify (PR 424): the conventions followed here.

## Expected Deliverables

### The verify contract

Review cold, against T.81 and the spec, not the build's report: re-derive both fixtures,
show them red on `main` and green on the build, find every copy of the predictor rule,
check the refusal and its classification, the version bump and its documents, the corpus
digests against `main`, the mutants (the build's ten and own), the gates and the seed
regeneration, and any out-of-scope change. Output exactly ONE of: ✅ APPROVED /
⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Any change to `src/` (none was needed), and STAGE-042's other five findings.

## Return Criteria — how to hand back

Fill the `handback:` front-matter (with a real `tokens_total`) and the `## Handback`
section, set both statuses to `completed`, and return the verdict.

---

## Handback

### Execution notes

- **Branch / PR:** `verify/spec-115-restart-first-row` (stacked on `fix/spec-115-restart-first-row`), PR_LINK
- **Completed at:** 2026-12-02
- **All acceptance criteria met?** yes, AC1 to AC12, each checked with my own evidence below.
- **For `verify`:** ✅ APPROVED at build head `360469c`, with two non-blocking follow-ups (F-1, F-2). No `src/` change.

#### 1. The bug and the fix

- **Fixtures re-derived by hand from T.81** (H.1.2.1 prediction, F.1.2.1 / Table F.1
  categories and magnitudes, Annex C codes, F.1.2.3 1-bit padding). S (`Nf = 1`, 3 × 4,
  predictor 2, `Ri = 6`): differences −28 +10 +10 / −10 −15 +10 / −78 +10 +10 / −10 −15
  +130, and the absolute-row reading gives `50 105 140 / 40 90 270`. T (`Nf = 2`, 2 MCUs × 4,
  predictor 7, `Ri = 4`): MCU-order differences −28 +72, +4 −10, +20 −20, +18 −15 / −68
  +92, +10 −10, +4 −4, +13 −13, and the absolute-row reading gives `60 220 105 185 / 64
  216 97 187`. Both match the spec and the test constants exactly.
- **My own decoder** (`spec-115-verify-t81dec.py.txt`, written from T.81, none of the
  crate's code) decodes the spec's bytes to the expected samples under the T.81 rule and
  to `main`'s values under the absolute-row rule.
- **`main` 0fe35b3 observed** in a scratch worktree with a probe test (`decode_into` and
  `decode_window_into`): S gives `… 50 105 140 40 90 270`, T gives `… 60 220 105 185 64
  216 97 187`, the windows carry the same errors, and the 3 × 2 `Ri = 2` stream decodes
  `Ok` to `138 139 130 141 132 135`. S patched to `Ri = 4` and T patched to 1 or 3 fail
  only with `LjpegUnexpectedMarker` on `main`. The build gives the expected samples on
  both paths and refuses all four with the new variant and the right fields.
- **Randomised independent oracle:** my own T.81 encoder (`spec-115-verify-t81enc.py.txt`)
  wrote 300 streams over `Nf` 1 and 2, `P` 2/8/12/14/16, `Pt` 0 to 2, predictors 1 to 7
  and `Ri = k × X` for `k` 0 to 3. The build decodes all 300 to the encoder's samples,
  dense and through a stride-offset clipped window with sentinels intact. `main` differs on
  exactly 146, which are exactly the streams where my decoder's two readings differ
  (predictor 2 to 7 with more than one interval).
- **Adobe `dng_validate` 1.7.1** (stage 1, local only): S and T wrapped as one-strip
  `LinearRaw` DNGs decode to the expected samples; so do all 58 random streams with
  predictor 2 to 7, a restart interval, `P` 8 or 16 and `Pt = 0`.
- **The strip path end to end:** the same wrapped S and T DNGs through
  `Container::sensor` and `plane::unpack_into` on the build give the expected samples, and
  S at `Ri = 4` is refused with the buffer untouched.
- **Every copy of the rule:** the decoder's two sites (`reconstruct_window`,
  `reconstruct_two_component_window` via `predict_component`'s `first_line`), the test
  helpers `lj92_differences` and `lj92_two_component_differences`, the test reference
  decoders `reference_decode`, `reference_decode_two_component` and
  `reference_reader_decode_into`, and `examples/fuzz-seeds.rs` `lj_encode` all use "count
  in the interval below the MCUs per row". A grep for `r == 0`, `row == 0` and `y == 0`
  finds no other copy in `src/`, `tests/`, `examples/` or `fuzz/`.
  `tests/support/tiff.rs`'s encoder has no restart interval, and `encode_random_stream`
  only feeds the buffered-reader comparison. No other `src/` file builds a SOF-3 stream.

#### 2. The refusal

- `parse_headers` refuses at `MARKER_SOS`, after the point-transform check and before the
  table resolution and the `Frame` is returned, so before any write on every path (both
  `plane` call sites go through `parse_headers` first).
- Mid-row intervals refused (3 × 2 `Ri = 2`, T at 1 and 3, S at 4); whole-row multiples
  (`Ri = X`, `2X`, `3X`, and a short final interval) and no-DRI streams decode, per the
  300-stream run and the build's tests.
- `tests/error_kind.rs` has the variant as `Corrupt`; the counts go 83 → 84 variants and
  Corrupt 33 → 34, the same in DEC-051's tally line, and `just test` passes them.

#### 3. The version bump and the corpus

- `DEVELOP_VERSION` is `"9"`, with a `"9"` paragraph in `src/lib.rs`; seven pins in six
  test files, `docs/determinism.md` and the CHANGELOG `[Unreleased] → Fixed` entry agree.
- **Corpus digests, `main` against the build:** a scratch example hashed each of the 17
  manifest files' `unpack_into` plane and `develop_into` output (FNV-1a 64) on both trees.
  All 17 lines are identical (16 planes, plus the K-3 III PEF's same
  `UnsupportedCompression` on both). Non-PB digests are in the notes folder.

#### 4. Mutants (scratch worktree copy, restored in a `finally` block)

- The build's M1 to M10: all red, each by its named test. My probe over the 300 random
  streams also goes red for every decoder mutant (M1 73, M2 73, M3 79, M4 62, M6 88,
  M7 158, M8 95 of 300).
- My own, red: V1 and V2 (the interval counter resets to 1, `Nf` 1 and 2), V4 (refuse only
  a zero width), V5 (refuse only below one row), V6 and V7 (first row one sample short,
  `Nf` 1 and 2), V8 (`Nf = 2` first row as the plane width), V10 (the error reports `Ri` as
  `mcus_per_row`), V13 (`lj92_two_component_differences` on the old rule).
- My own, green:
  - V9 (`Nf = 1` first row against the visible width): equivalent, because intervals
    are whole rows, so a visible sample's count in the first row is its column.
  - V11 and V12 (`reference_decode` and `reference_decode_two_component` on the old rule):
    equivalent in use, since both are only driven with `Ri = 0` streams. Their rule is
    correct but no test can see it. Not a defect.
  - V3 (drop the `Ri != 0` guard): not equivalent for a zero-width frame. See F-1.
- Script and output: `spec-115-verify-mutants.py.txt`, `spec-115-verify-mutants-output.txt`.

#### 5. Gates

- `just test` (bare, corpus set): 1,152 passed, 0 failed, 1 ignored (the standing SB-1 test); 17/17 corpus files present, no tier-B test skipped (the optional SDK cross-checks skip as usual).
- `just validate`, `just decisions-index` (`INDEX.md` unchanged) and `just cost-audit` pass.
  `just decisions-audit` reports 0 structural errors (its 1,044 scope warnings are standing), and `--changed` matches no active decision.
- **Seeds:** `cargo run --example fuzz-seeds` in a clean copy of the build leaves `git
  status` empty, so the committed seeds regenerate byte for byte, and only the two new
  files differ from `main`. `restart-not-whole-rows` differs from `valid-restart-p8` in one
  byte (`Ri` 4 → 6). `valid-restart-pred2-p8` decodes the same under my decoder and the
  build; the old rule would give out-of-range values such as 65477.
- I did not re-run the 10-minute fuzz targets; the build's runs (ljpeg 12.0M, plane 6.8M,
  611 s each, 0 crashes) are taken from its handback.

#### 6. Out-of-scope changes

None. The 18 files are the spec's outputs plus the deviations the build declared
(two more `DEVELOP_VERSION` pins, `tests/error_kind.rs` and DEC-051's tally). The
production hunks in `src/ljpeg.rs` are only the refusal, the two rule sites and their docs.
No PROJ-007 or PROJ-008 file, no `-PB` file or derived value, no `dng_validate` use in
the repo.

### Cost self-report

- **Tokens (total):** 13,565,987 (a floor, measured before the handback commit)
- **Estimated USD:** 9.73
- **Duration (minutes):** 15
- **Source of the number:** this session's transcript, per `docs/cost-tracking.md`
  "Measuring a cycle" (deduplicated by `message.id`, largest `output_tokens`).

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none in the build beyond those its handback declares, all sound.
- **Follow-up work identified:**
  - **F-1 (follow-up, not blocking):** a frame with `X = 0` (which `parse_frame_header`
    accepts) and a nonzero `Ri` is now refused as `LjpegRestartIntervalNotWholeRows {
    restart_interval, mcus_per_row: 0 }`, where `main` returned an empty `Ok`. It is loud
    and consistent with T.81 (no `Ri` is a multiple of zero MCUs), but neither DEC-096 nor
    the CHANGELOG mentions it, and no test pins it (mutant V3 survives). Ship can add one
    sentence to DEC-096 and a two-line test (`X = 0`: `Ri = 0` accepted, `Ri = 2` refused).
  - **F-2 (note):** `reference_decode` and `reference_decode_two_component` now carry the
    new rule but are only driven at `Ri = 0`, so a regression there would be invisible.
    Harmless today; worth one restart case if they are ever used to judge restart output.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the rule. "Compare digests over the corpus" has no repo tool, so I wrote a
   scratch example; the test pins cover develop output but not every raw plane.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — DEC-051 (the error registry and its counts), as the build also noted.

3. **If you did this task again, what would you do differently?**
   — Write the random independent encoder first: it checked the decoder, the window path,
   the old rule on `main` and every decoder mutant in one probe.
