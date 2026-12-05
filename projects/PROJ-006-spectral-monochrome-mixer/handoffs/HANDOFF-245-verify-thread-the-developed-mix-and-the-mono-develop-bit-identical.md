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
  id: HANDOFF-245
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-05
  status: completed                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-121

project:
  id: PROJ-006
  stage: STAGE-041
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
  tokens_total: 25059087           # REAL combined count — what cost-audit reads
  estimated_usd: 16.39             # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 65
  branch: claude/spec-121-verify
  pr: null
  completed_at: 2026-12-05         # YYYY-MM-DD
  notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the final commit and the CI wait over transcript 5e82f4f0-dc00-46fc-9588-56553437e4be.jsonl (105 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 244 + cache-creation 266,875 (all 1-hour) + cache-read 24,737,824 + output 54,144, priced per component at 5 and 25 USD per million (cache reads 0.1x, 1-hour writes 2x). Verdict approved with no source change; FU-1 to FU-3 follow-ups."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---


# HANDOFF-245: Thread the developed mix and the mono develop, bit-identical for any thread count

## Delegation Summary

`claude-opus-5` (acting as architect, the PROJ-006 orchestrator) hands `SPEC-121` to a cold
`claude-opus-5-5` session (acting as verifier) for the **`verify`** cycle of the build in
PR 461 (`feat/spec-121-threaded-develop`, head `eeb7026`, HANDOFF-244's handback).

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md` (onyx's DEC-129
  reply: the three conditions)
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
  (output-identical is the gate; time is judged on rounds)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-121-thread-the-developed-mix-and-the-mono-develop-bit-identical.md`
- **Build handback:** HANDOFF-244; build evidence in the notes folder
  (`spec-121-build-*.txt`, the design's `spec-121-design-*`).
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-102` (proposed): the six rules under review.
- `DEC-101`, `DEC-095` items 2 to 4, `DEC-093` item 3, `DEC-092`, `DEC-044`, `DEC-060` §1
  and §2, `DEC-091` items 7 to 9.

### Constraints that apply

- `no-panics-on-untrusted-input`, `oracle-must-be-shown-red`, `test-before-implementation`.
- STAGE-041: output-identical; `DEVELOP_VERSION` `"9"` and `MONO_MIX_VERSION` `"1"` do not
  move.

### Prior related work

- HANDOFF-243 (SPEC-120 verify, its F-4 and F-5 notes), PR 457.

## Expected Deliverables

A verdict on PR 461, every acceptance criterion checked independently, adversarial checks
(thread counts, tiny planes, orientations 5 to 8, the fix and the normalise order, the
scratch length, allocations), the AC8 guard re-run against `main`, mutants beyond the
build's eleven, the timeline, this handback and its cost. The verify PR targets
`feat/spec-121-threaded-develop`.

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold. Output exactly ONE of:
✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Any source change beyond a minimal in-scope fix; PROJ-007 and PROJ-008 files; merging.

## Return Criteria — how to hand back

Fill the `handback:` front matter and the `## Handback` section; set both statuses to
`completed`; return the verdict.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `claude/spec-121-verify`, PR VERIFYPR (https://github.com/jysf/irradiance/pull/VERIFYPR), base `feat/spec-121-threaded-develop`.
- **Completed at:** 2026-12-05
- **All acceptance criteria met?** yes, each checked against the code and re-measured here
  (Mac16,8, M4 Pro, 14 cores; the corpus at `~/PSeven/experiments/crustimg_redo_plus/images`).
- **For `verify`:** ✅ APPROVED at `eeb7026`. No source change. This branch adds this
  handback, the timeline line, and one spec-text correction (16 DNGs, below).

**The code, read cold** (the diff against `41ac9f4`):

- Every check stays in `develop_core` before `run_passes`; the scratch check uses
  `mix_bands` from the same `band_count` and `mix_pass_rows` that `developed_mix_bands`
  uses, so the length and the bands cannot disagree. `scratch_len` and
  `scratch_len_threaded` share one body (`scratch_len_for`).
- Rule 3.1: `copy_and_fix_bad_pixels` is called on the calling thread in both fix arms, with
  no `threads` argument. Rule 3.2: the normalise (`normalize_active_area_bands`,
  `normalize_active_area_in_place_bands`) and the warp (`warp_framed_into`) are two separate
  calls, each with its own `run_row_bands` scope, so the normalise's threads are joined
  before the warp plans; the mix's strip pass likewise returns before its warp. No mutant
  can express a fused scope without restructuring, so this one is checked by reading.
- Rule 3.3: `crop_ranges_of_out_rows` matches `output_coords_from_crop` for all eight
  orientations; `framed_walk` subtracts the band's first index once and offsets by
  `xs.start · step_x`. Rule 3.5: the transposed segment carve reverses the band order for
  6 and 7 and sets `col0 = n − c1`; `OffsetSink` / `SegmentSink` write through `get_mut`.
- Every one-band path (`threads <= 1`) is the pre-change call with offset 0; the hot loops
  take their band offset once per row (`out_y.wrapping_sub(first_row)`, `ay − first`), and
  the single-thread mix writes through `SlotSink`, main's write.
- Panic-freedom: every new slice is `split_at_mut_checked` / `get_mut` with a typed
  fallback; no indexing, no `unsafe`. `DEVELOP_VERSION` `"9"`, `MONO_MIX_VERSION` `"1"`.

**AC1 to AC6, the suite and gates.** `IRRADIANCE_CORPUS_DIR=… just test`: 1,218 passed,
0 failed, 1 ignored, 74 binaries (corpus-status: 17/17 manifest files present; the debug
`*_alloc` re-run includes `develop_threaded_alloc`). `just lint-ci`, `fmt-check`,
`doc-check`, `lint-no-allow`, `wasm-check`, `validate`, `cost-audit`, `decisions-audit`:
all exit 0. `decisions-audit --changed origin/main` (advisory) names DEC-101 and DEC-102;
the change is consistent with both.

**Adversarial tests of my own** (scratch only, `spec-121-verify-adversarial.rs.txt` in the
notes folder; about 85 s in the corpus profile, too slow for CI's debug job, so not
committed). Both threaded entries against `develop_with_into` at threads 5, 6, 9, 11, 13,
15, 16, 17, 31, 33, 39, 40, 41, 47, 100, 1000 and `usize::MAX` (plus 0 to 3, 8, 64),
orientations 1 to 8, both framings, `warp_alpha` 1, 0.37 and 0, orientation on and off,
and a `dst` one sample long (the same refusal, nothing written):
- mono: a one-row `ActiveArea`, one-row and one-column crops, a 12 × 260 tall and a
  200 × 11 wide plane, the 37 × 29; each with no opcode, the fix, an off-centre barrel warp,
  and both, on a plane with stuck rows, columns and a stuck block crossing every seam:
  1,920 options values developed, zero mismatches.
- mix: one-row, one-column and 2 × 2 crops, a 4 × 4 `ActiveArea`, an 81 × 9 wide and a
  16 × 290 tall crop; each plain, warped, warped with the fix, and with the CA list: 2,304
  developed, zero mismatches (the tall one runs the transposed carve with up to 290 bands).
- hostile mix headers (`u32::MAX` square, `2^31` square, `2^20 × u32::MAX`,
  `u32::MAX × 2`, with and without the warp), `scratch_len_threaded` at 0 to
  `usize::MAX`: no panic; equal to `scratch_len` at 0 and 1; otherwise the length grows or
  is the typed overflow refusal `DevelopScratchWrongLength { u64::MAX, 0 }`.

**AC7, the sweep, re-run independently** (the design's example in a scratch worktree of
`eeb7026`, never committed, `THREADS=3,7,13`, counts the build did not use): 672 lines
(104 refusals) over 16 DNGs, zero mismatches, 819 s; every single-thread digest equal to
the build's run (`spec-121-verify-thread-sweep-output.txt`).

**16 or 17 DNGs: 16.** The corpus manifest has 17 files: 16 DNGs and `K3III.PEF`. The
sweep walks `.dng` files only, and both the design's and the build's outputs list the same
16. The spec's "17 DNGs" counted the manifest; corrected to 16 in the spec's Context and
AC7 (this branch's only spec edit).

**The build's departures weaken nothing.**
- The oracle needle (`tests/develop_oracle.rs`): the same text re-indented four columns,
  still asserted to match exactly once, and `the_oracle_is_red_on_an_orientation_fault`
  still passes in the suite.
- The four dropped `.clone()` calls: a diff of the design's failing-tests diff, applied to
  `41ac9f4`, against the committed tests shows only `o.clone()` / `mix.clone()` becoming
  `o` / `mix` on a `Copy` type; no assertion changed. `tests/perf_bench.rs` is identical.
- `for_each_out_pixel` taking a row range with its twin merged: `main`'s twin had no
  tests of its own; `both_gathers_walk_through_the_traversal_helper` still counts one call
  in each gather, and the tile-order test passes `0..H`.

**Mutants: twelve of my own, beyond the build's eleven**, in a scratch worktree, each a
one-match substitution (count asserted), `src/` restored from git after each and clean at
the end; tests `develop_threaded`, `develop_threaded_alloc` and my adversarial file,
corpus set. All twelve red, each on at least one of the design's own tests:
- V1, the framed walk's `xs.start` offset dropped: both AC1 tests, the held files.
- V2, the warp-alone normalise's band offset dropped: AC1 mono, the held files.
- V3, the in-place normalise's bands carved from plane row 0: AC1 mono.
- V4, the warped mix's band rows without the `ActiveArea` top: AC1 mix.
- V5, the warped mix's `A1` band offset 0: AC1 mix, the held files.
- V6, the transposed segment's `col0` not subtracted: AC1 mix.
- V7, the mix's band count taken over `ActiveArea` rows without a warp: AC1 mix, both AC6
  tests, the held files.
- V8, V9, V11, the gather's, the mix's and the framed warp's one-band test as `threads < 1`
  (so one thread takes the banded path): both AC6 tests (allocation at one thread).
- V10, orientations 5 and 6 taken as crop rows: both AC1 tests.
- V12, the unwarped mix's output-row band offset 0: AC1 mix, the held files.
Log and script: `spec-121-verify-mutants.txt`, `spec-121-verify-mutants.sh.txt`.

**Fuzz with the threaded entries.** The committed `develop` target never calls a threaded
entry, so AC10's ten-minute run reached only the shared checks and the single-thread
passes. A scratch copy of it (`spec-121-verify-fuzz-develop-threaded.rs.txt`) also runs
both threaded entries at 2 to 10 threads (from the input) and asserts the single-thread
result and bytes: 9,330,551 runs in 601 s from a 1,881-file corpus plus the 38 seeds, no crash, no
mismatch (FU-2).

**AC8, rounds** (2026-12-05 10:57 to 11:31, T = 8, median-of-bests, five rounds, one body
per run; `main` `41ac9f4` built in a scratch worktree with its own target; the harness
starts both from equal-length links). **Not a quiet machine:** load 4.3 to 10.3 (Spotlight
and WindowServer from other sessions; it never fell below 4 for long), recorded per body
in `spec-121-verify-rounds-output.txt`. Every child's digest equals its partner's.
- Single-thread guard against `main` (ceiling 1.04): `develop` Q3 1.022, Q2 1.004, SL3
  1.017, **M11 0.982** (the build's 1.023 is not reproduced), Pixel 7 Pro 1.013, Q2
  Monochrom 1.020; `developed_mix` Q3 0.983, Q2 0.983, SL3 0.990, M11 1.018, Pixel 0.997;
  `developed_mix_scratch` Q3 0.984, Q2 0.984, SL3 0.982, M11 1.017, Pixel 0.996. The
  threaded rows print "no children" and each run exits 1 for that alone.
- Threaded rows in the branch binary: mono `develop_threaded` Q3 417.2 to 68.9 ms
  **0.165**, Q2 0.174, SL3 0.172, Q2 Monochrom 0.167 (ceiling 0.24); M11 86.0 to 12.5
  **0.145**, Pixel 7 Pro 0.130 (ceiling 0.20); `developed_mix_threaded` Q3 2,212.6 to
  303.2 **0.137**, Q2 0.136, SL3 0.134, M11 0.135, Pixel 0.138 (ceiling 0.18).

**AC9, peaks** (the same rounds): `develop_threaded` within 0.5 MB of `develop` on every
body (Q3 456.5 against 456.1 MB); `developed_mix_threaded` Q3 463.1 against 457.4 MB
(1.012x), every other body 1.010x to 1.014x. The build's `reports/perf/spec-121.toml`
agrees.

**Findings** (all follow-ups; no ship-blocker):
- **FU-1 (follow-up, low).** The mix's threaded scratch and the threads spawned grow with
  `threads` up to the strip pass's rows, as `DEC-102` rule 4 states:
  `scratch_len_threaded` on the Q3 luma mix is 121.8 MB at 1 thread, 169.8 MB at 64,
  883.9 MB at 1,000 and 4,960.7 MB at `usize::MAX` (about 6,300 bands, so about 6,300
  threads); the M11's band region is 0.23 MB, 1,000x at 1,000 threads. Exact and typed, but
  the rustdoc does not tell a caller to pass about `available_parallelism`. Suggest one
  sentence in `develop_with_into_threaded`'s and `scratch_len_threaded`'s docs.
- **FU-2 (follow-up, low).** The committed `develop` fuzz target does not call the threaded
  entries (above). Suggest adding the threaded equality the scratch copy ran.
- **FU-3 (follow-up, process).** The AC8 guard asks for a quiet machine; neither the build
  (load 4.6 to 24.4) nor this verify (4.3 to 10.3) had one. The two sets agree on every
  ceiling and the M11 row moved from 1.023 to 0.982, which reads as noise.

### Cost self-report

- **Tokens (total):** 25,059,087 (a floor: measured before the final commit and the CI wait)
- **Estimated USD:** 16.39 per component under `docs/cost-tracking.md` "Pricing" (5 and 25 USD
  per million, cache reads 0.1x, 1-hour cache writes 2x)
- **Duration (minutes):** 65 (first to last transcript line at measurement)
- **Source of the number:** this session's own transcript (the scratchpad's session id,
  `5e82f4f0-…jsonl`, no subagents), deduplicated by `message.id`, largest `output_tokens`
  per message, input + cache creation + cache read + output.

### Drift and new artifacts

- **New decisions emitted:** none (`DEC-102` stays proposed until the ship).
- **Deviations from spec:** none in the code. The spec's "17 DNGs" corrected to 16.
- **Follow-up work identified:** FU-1, FU-2, FU-3 above, for the ship to disposition; and
  the ship's own `DEC-102` acceptance with the `DEC-060` §2 and `DEC-095` item 3 amendment
  lines, then `just decisions-index`.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — "17 DNGs": the design counted the manifest, the sweep walks DNGs. One `find` settled
   it, but two documents carried the number.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That the fuzz target AC10 names does not reach the code the spec adds; a spec that
   adds an entry should say whether its fuzz run is meant to cover it.

3. **If you did this task again, what would you do differently?**
   — Start the rounds first, while the machine was at its quietest, and run the CPU-heavy
   sweep, mutants and fuzz after them.
