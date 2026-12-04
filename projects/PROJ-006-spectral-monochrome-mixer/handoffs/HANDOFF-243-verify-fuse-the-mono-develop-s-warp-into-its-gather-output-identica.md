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
  id: HANDOFF-243
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-04
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-120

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
  tokens_total: 13908814           # REAL combined count — what cost-audit reads
  estimated_usd: 9.94              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 83
  branch: claude/spec-120-verify
  pr: 457
  completed_at: 2026-12-04         # YYYY-MM-DD
  notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the final commit and the CI wait over transcript 24d28d28-7741-4119-8f47-a30d70483dbf.jsonl (79 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 157 + cache-creation 179,751 (all 1-hour) + cache-read 13,676,972 + output 51,934, priced per component at 5 and 25 USD per million (cache reads 0.1x, 1-hour writes 2x); 70.58 at list rate with no cache discount. Verdict approved with no source change: V-1 and V-2 tests, V-3 CHANGELOG wording."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-243: Fuse the mono develop's warp into its gather, output-identical

## Delegation Summary

`claude-opus-5` (acting as architect, the PROJ-006 orchestrator) hands `SPEC-120`
to a cold `claude-opus-5-5` session (acting as verifier) for the **`verify`** cycle of the
build in PR 456 (`feat/spec-120-mono-fused-warp`, head `1b826ea`, HANDOFF-242's handback).

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-120-fuse-the-mono-develop-s-warp-into-its-gather-output-identica.md`, judged as designed (PR 455, merged at `23234b5`).
- **Build handback:** `HANDOFF-242` (8 pre-registered mutants, the corpus sweep, the rounds, the M11 row at 1.029x of a 1.04x ceiling).
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `DEC-101` (proposed by the design, accepted at ship) — the mono develop warps straight into its frame, from a plane normalised in place, and its scratch stays exact (`P` with the fix, `A` with a warp alone).
- `DEC-095` items 1 and 2 — the hoisted `RadialMap` and the developed mix's framed warp this reuses.
- `DEC-060` §1 to §4 — the exact-length scratch and the layout `DEC-101` amends.
- `DEC-061` §4, `DEC-069` §1 — black and `GainMap` on raw coordinates before the warp.
- `DEC-091` items 7 to 9 — the rounds that judge AC8.

### Constraints that apply

- `no-panics-on-untrusted-input`, `oracle-must-be-shown-red`, `test-before-implementation`.
- The `-PB` Q3, M11 and SL3 carry no licence: no report or pixels from them are committed.
- `dng_validate` is a local check only.

### Prior related work

- `HANDOFF-242` — the build. `PR 456` — https://github.com/jysf/irradiance/pull/456
- `HANDOFF-230` (SPEC-114 verify) — the conventions followed here.

## Expected Deliverables

### The verify contract

Review cold, against the spec, not the build's report: every acceptance criterion
against the code; panic-freedom on every new index and stride path; that the strided
warp and the in-place normalisation stay tileable by rows; the suite; own tests, each
shown red on a fault; own mutants in a scratch copy; SPEC-112's sweep main against
the branch; own AC8 rounds against `main` at equal-length paths with the load recorded
and a judgement on the M11 row; the CHANGELOG and doc text; the build's departures
(the gather made test-only, the unused `_out_height`); and the build's cost basis.
Output exactly ONE of: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Any output change or version bump (a blocker if found), a new baseline, a CI time
  gate, PROJ-007 and PROJ-008 files, rewriting the build's cost numbers.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `claude/spec-120-verify`, PR 457 (https://github.com/jysf/irradiance/pull/457), base `feat/spec-120-mono-fused-warp`.
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** yes, each checked against the code and re-measured
  here (Mac16,8, M4 Pro, release, the corpus at `~/PSeven/experiments/crustimg_redo_plus/images`).
- **For `verify`:** ✅ APPROVED. No source change was needed; this branch adds two tests,
  a CHANGELOG correction and this handback.
- **The code, read cold** (the diff against `23234b5`): `run_passes`' two warp arms call
  `warp_framed_into` with stride `aw` (from `[0, A)`) and `W` (from the fixed plane at
  `top·W + left`); neither calls `apply_warp_into` or the gather. The in-place normalise
  dispatches the same four `(Blacks, gains)` closures as `normalize_active_area_for`
  with `(raw_x, raw_y)` and `(left, top)` for the `GainMap`. `layout_len` is `A` and `P`;
  `develop_core`'s exact check is unchanged. `RadialMap::with_stride` changes only the
  stride; `bilinear_taps` still clamps into the `ActiveArea`. `DEVELOP_VERSION` `"9"`,
  `MONO_MIX_VERSION` `"1"`.
- **Panic-freedom.** Every new read and write is a `get` / `get_mut` with a fallback.
  The in-place row is `plane.get_mut(start..start + aw)` from checked `u64` arithmetic,
  skipped when absent. `RadialMap::sample` and the identity arm use wrapping
  `y·stride + x`; with `y < 2^32` and `stride < 2^32` it cannot wrap on a 64-bit target,
  and on a 32-bit one the plane exists in memory so every reachable offset fits. The
  view is `plane.get(origin..).unwrap_or(&[])` with saturating arithmetic. Size-1
  (1 × 1), one-row (6 × 1), one-column (1 × 4) and borderless areas are in AC3 and
  V-1; zero-size areas stop at `radial_plan`'s `Empty` or never reach the passes
  (`resolve_geometry`). V-2 adds a short view and overflowing strides.
- **Tileable by rows.** The in-place normalise reads and writes each sample at one
  index with no carried state, so any row tiling leaves the same plane (V-1 checks a
  reverse one-row tiling). The framed walk carries nothing between crop rows but
  `RadialMap::row`. Two notes for SPEC-121, not defects: the warp's taps can reach any
  `ActiveArea` row, so the normalise must finish before any warp band starts; and under
  orientations 5 to 8 a band of crop rows is a band of output columns, so banding `dst`
  by output rows means banding crop columns there (legal, since each pixel's value is
  independent). The developed mix's walk has had the same shape since SPEC-112.
- **Suite.** `just test` with the corpus: 1,199 passed, 0 failed (the alloc re-run
  included). Gates: `just lint-ci` (red at first on V-2's `vec!`, fixed before the
  commit), `just fmt-check`, `just doc-check`, `just lint-no-allow`, `just wasm-check`,
  `just validate`, `just cost-audit`, `just decisions-audit`: all pass.
  `just fuzz-develop 610`: 18,705,674 runs in 611 s, no crash.
- **Mutants** (12, in a scratch worktree of the branch, the file restored after each and
  checked equal at the end; lib plus `mono_fused_warp`, `develop_scratch`,
  `develop_scratch_alloc`, `warp`, `warp_alpha`, `black_levels`, `gain_map`,
  `develop_options`, corpus set). Every one red:
  - V-M1, the in-place loop skips the last `ActiveArea` row: V-1, the pins.
  - V-M2, it skips the last column: V-1, the pins.
  - V-M3, the in-place `GainMap` origin `(0, 0)`: the pins.
  - V-M4, the warp-alone arm at stride `W`: the pins, `each_case_equals_its_composition_from_public_parts`, `black_is_applied_before_the_warp`, `develop_into_crops_from_the_warped_active_area_not_the_warped_crop` (no corpus test sees it: the Pixels have `A = P`).
  - V-M5, `with_stride` a no-op: AC3, the pins, the corpus pins.
  - V-M6, the in-place rows indexed by `ay` with the closure on `raw_y`: V-1, the pins.
  - V-M7, the lower tap row at the width, not the stride: AC3, the pins, the corpus pins.
  - V-M8, the `Pattern` arm's closure on `x − left`: the pins.
  - V-M9, the in-place normalise skipped: the pins and the corpus pins.
  - V-M10, a row outside the plane unwraps: V-1 (the fault it was written for).
  - V-M11, the identity arm indexes: V-2 (the fault it was written for).
  - V-M12, the framed walk skips the last crop column: 16 tests.
  Log and patches in the notes folder (`spec-120-verify-mutants.txt`,
  `spec-120-verify-mutants.py.txt`).
- **AC6, the sweep** (`spec-120-design-sweep.rs.txt` as an example in two scratch
  worktrees, `main` `23234b5` and `1b826ea`, never committed): 1,984 lines a side; 96
  lines differ, every one `mono_luma_*_SCRATCHLEN` at `warp_alpha` 1, 0.5 and 0.37, both
  framings, orientation on and off, eight files; no digest, refusal (324) or mix line
  differs. The diff is byte-identical to the build's (`spec-120-verify-sweep-diff.txt`).
- **AC8, rounds** (each binary started from a hard link at `scratchpad/L/main/perf-bench`
  or `scratchpad/L/brch/perf-bench`, equal path length; `--rounds 5 --entry develop`,
  one body per run, 16:08 to 16:41; median-of-bests, branch over `main`; every child's
  digest equal). Load was 3 at the start; another project's exiftool sweep pushed it to
  20 to 46 from 16:23 to 16:29 (Q2 Monochrom, Pixel, the first M11), so the Pixel and
  M11 were re-run at load 2 to 4 and both sets are below.
  - mono `develop`: Q3 0.651 [394.8–412.7 vs 594.9–624.3 ms, disjoint], Q2 0.672, SL3
    0.642, Q2 Monochrom 0.665 (ceiling 0.72); Pixel 7 Pro 0.870 under load, 0.869 quiet
    [247.7–250.1 vs 284.0–287.0] (ceiling 0.93).
  - M11 (ceiling 1.04): 1.002 under load, 0.993, 1.007 quiet; every range overlapping.
  - `developed_mix` / `developed_mix_scratch` (ceiling 1.04): Q3 1.002 / 0.997, Q2
    1.000 / 1.000, SL3 1.012 / 0.988, Pixel 1.007 / 1.028 under load and 1.002 / 1.000
    quiet, M11 0.989 / 0.997, 0.998 / 0.999, 0.999 / 0.998.
- **The M11 row is noise.** Its path is unchanged (no `OpcodeList1` or `OpcodeList3`, so
  `run_passes`' `(None, None)` arm). Three branch-against-`main` sets give 1.002, 0.993
  and 1.007; `main`'s binary against a byte copy of itself gives 1.001; `main` against
  the branch gives 0.975 (the branch 2.6 % slower in that set), all with overlapping
  ranges about 5 ms wide on an 86 ms row. Read as branch over `main`, the sets span
  0.993 to 1.026 around a null of 1.001: that spread is the noise, and the build's
  1.029 sits at its edge, under the 1.04 ceiling.
  The build started its own binary by a relative `cargo run` path and `main`'s by a
  long absolute one, which this verify's equal-length links remove.
- **AC7, peaks** (the same rounds, branch over `main`): mono `develop` Q2 0.798, Q2
  Monochrom 0.798, Q3 0.790, SL3 0.786, Pixel 7 Pro 0.787 (ceiling 0.84); M11 1.000;
  the mix rows unchanged. The build's `reports/perf/spec-120.toml` agrees.
- **CHANGELOG and docs.** The figures (94,707,712 to 47,443,968; 120,992,768 to
  60,496,384; 22,701,936 to 11,350,968; 94,887,936 bytes) match the code and the
  sweep. One fix (V-3): the entry said the old lengths were "released in 0.2.7";
  `scratch_len` and `develop_with_scratch_into` arrived in 0.2.2 and every release to
  0.2.7 reports `2A` and `P + A`. The module doc, `develop_into`'s "Allocation",
  `scratch_len`'s, `run_passes`' table and `warp_framed_into`'s read true.
  `develop_into`'s "Errors" still says "whatever `apply_warp_into` returns", which the
  develop no longer calls; the framed warp returns the same refusals in the same order
  (`radial_plan`), so the listed set is right and it is left as is.
- **The build's departures are acceptable.** The gather as `#[cfg(test)]`: its one
  remaining caller is the framed warp's oracle, and keeping it compiled in the library
  would trip `dead_code`. `_out_height`: crate-private, keeps the spec's call shape and
  the tests' calls, and the walk bounds every write by `get_mut` on `dst`; dropping it
  is a later tidy, not a defect.
- **The build's cost basis.** HANDOFF-242 put 63.76 USD (list rate, no cache discount)
  in `estimated_usd`, with 9.13 per component in its note. SPEC-110 to SPEC-114 (every
  STAGE-041 build and verify so far) recorded the per-component figure (for example
  SPEC-114's build 15,176,854 tokens at 10.43 USD), and `docs/cost-tracking.md`
  "Pricing" withdraws the flat list-rate rule. So 9.13 is the comparable number; the
  build's entry is left as written for the ship to decide.

### Cost self-report

- **Tokens (total):** 13,908,814 (a floor: measured live before the final commit and the CI wait)
- **Estimated USD:** 9.94 per component under `docs/cost-tracking.md` "Pricing" (5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x); 70.58 at list rate with no cache discount, for comparison with HANDOFF-242's headline only
- **Duration (minutes):** 83 (first to last transcript line at measurement)
- **Source of the number:** this session's own transcript (`24d28d28-…jsonl`, the
  scratchpad's session id, no subagents), per `docs/cost-tracking.md` "Measuring a
  cycle": deduplicated by `message.id`, largest `output_tokens` per message, input +
  cache creation + cache read + output; every message `claude-opus-5-5`.

### Drift and new artifacts

- **New decisions emitted:** none (`DEC-101` stays proposed until the ship).
- **Deviations from spec:** none. The verify added V-1, V-2 and V-3 only.
- **Follow-up work identified:**
  - For the ship: accept `DEC-101` and add the amendment lines to `DEC-060` §3 and §4 and
    `DEC-095` item 2, then `just decisions-index`; decide which of HANDOFF-242's two USD
    figures the spec records (per-component matches the stage).
  - For SPEC-121: the normalise must finish before any warp band; under orientations
    5 to 8 a band of output rows is a band of crop columns.
  - Optional tidy: drop `warp_framed_into`'s unused `out_height`.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The phrase "tileable by output rows": the walk is banded by crop rows, which are
   output rows only under orientations 1 to 4. The spec's own note ("loops over rows
   with no state carried between rows") is met; the output-row reading needs a word in
   SPEC-121's design.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That rounds must start both binaries from paths of equal length: the build's
   relative `cargo run` path against a long absolute `--against` path is the likeliest
   reason its M11 row read 1.029.

3. **If you did this task again, what would you do differently?**
   — Schedule the rounds before other sessions' evening jobs start; a third of them ran
   at load 20 to 46 and had to be repeated.
