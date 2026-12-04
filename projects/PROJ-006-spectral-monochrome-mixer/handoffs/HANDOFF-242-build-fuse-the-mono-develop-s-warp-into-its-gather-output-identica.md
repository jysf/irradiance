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
  id: HANDOFF-242
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 12554004           # REAL combined count — what cost-audit reads
  estimated_usd: 63.76             # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 72
  branch: feat/spec-120-mono-fused-warp
  pr: 456
  completed_at: 2026-12-04         # YYYY-MM-DD
  notes: "FLOOR measured live after the PR opened, before the CI wait, over transcript 8be6110c-1620-4859-b52e-f3867444a9e9.jsonl (75 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 150 + cache-creation 172,687 (all 1-hour) + cache-read 12,331,577 + output 49,590. estimated_usd is at list rate with no cache discount (5 and 25 USD per million), as the build brief asked; per component under docs/cost-tracking.md Pricing (cache reads 0.1x, 1-hour writes 2x) it is 9.13. The ship re-sums."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-242: Fuse the mono develop's warp into its gather, output-identical

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-120` to `claude-opus-5` (acting as
implementer) for the **build** cycle. The mono develop with a warp writes the warp straight
into `dst` through the crop and orientation map (`DEC-095`'s framed warp, given a row
stride), and with `FixBadPixelsConstant` normalises the fixed plane copy in place and warps
from it at stride `W` (`DEC-101`). No second `ActiveArea` buffer, no gather; every output
byte unchanged; `scratch_len` `P` with the fix and `A` with a warp alone, still exact.

**The scratch contract is settled:** the maintainer confirmed `DEC-101` item 4 on
2026-12-04 ("Keep exact length"). `develop_with_scratch_into` keeps checking the scratch
length exactly, and AC4 is as written.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
  (its Design Notes are binding: output-identical is the gate; judge time on rounds)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-120-fuse-the-mono-develop-s-warp-into-its-gather-output-identica.md`
  (the probe table, the prototype's numbers, the acceptance criteria, the failing tests,
  the rule-clause map, the mutants and the moved assertions are the contract)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The design probe** (outside the repo, notes folder
  `~/Library/Application Support/Claude/side-session-notes/local_583344fa-e7de-445f-8f7a-55ed5c422387/`):
  `spec-120-design-findings.md`; `spec-120-design-failing-tests.diff.txt` (apply it first,
  `git apply`, against `main` `426aa93`); `spec-120-design-red-on-main.txt`;
  `spec-120-design-prototype.diff.txt` (not lint-clean; `PROTO` comments; its identity arm
  and in-place loop are the shape, not the final code); `spec-120-design-sweep.rs.txt`
  (copy it to `examples/` in two scratch worktrees, never commit it);
  `spec-120-design-rounds-output.txt`.

### Decisions that apply

- `DEC-101` (proposed by this design): the four rules, the new `scratch_len`, the
  exact-length contract (item 4, confirmed by the maintainer on 2026-12-04). Accepted at ship, with amendment lines in `DEC-060` §3 and §4
  and `DEC-095` item 2.
- `DEC-095` items 1 and 2: the hoisted `RadialMap` and the framed warp this reuses.
- `DEC-060`: exact scratch (§1), no allocation in the scratch form (§2), the layout this
  amends (§3).
- `DEC-061` §4, `DEC-069` §1: black and `GainMap` on raw coordinates before the warp (the
  in-place loop must pass `raw_x`, `raw_y`).
- `DEC-043`: the crop scatter's affine walk. `DEC-091` items 7 to 9: rounds.
- `DEC-009`: the panic-free lints.

### Constraints that apply

- `no-panics-on-untrusted-input`: the strided view, the in-place loop and the framed write
  stay total for any geometry (a 1 × 1 or one-column `ActiveArea`, `m = 0`, crops of one
  pixel). `get`, never indexing.
- `oracle-must-be-shown-red`: each pre-registered mutant red, with the failing test named,
  in a scratch copy, never left in `src/`.
- `test-before-implementation`: apply the failing tests first and watch them fail.
- `no-new-top-level-deps-without-decision`, `#![forbid(unsafe_code)]`: none.

### Prior related work

- SPEC-112 (PRs 411 to 415): the framed warp for the mix, `RadialMap`, the rounds method.
- SPEC-065 (`DEC-060`): the scratch API and the allocation tests this moves.
- SPEC-113 and SPEC-114: `perf-bench --rounds --against` and how its ceilings were judged.

### The design's probe, in brief

Mac16,8, M4 Pro, release, scratch worktrees of `main` `426aa93`.

- Every held warped Leica (Q2, Q2 Monochrom, Q3, SL3) carries `FixBadPixelsConstant`, so
  it is in the `P + A` case; only the Pixels are `2A`. In-place normalisation is what frees
  `A` on the Leicas.
- `main`'s suite on the prototype: 1,164 passed, 6 failed, exactly the six moves. With the
  failing tests applied, all pass. Mutants M1, M3 and M5 red on the tests the spec names.
- Corpus sweep: 1,984 lines a side, every digest (1,004) and refusal (324) identical, 96
  `SCRATCHLEN` lines changed (the mono develop with a warp at α > 0 on the eight warped
  files), no mix line changed.
- Five alternating rounds against `main`'s binary: mono `develop` Q3 0.652, Q2 0.646, SL3
  0.634, Q2 Monochrom 0.654, Pixel 7 Pro 0.874, M11 1.011; the mix rows 0.984 to 1.038
  (load 13 to 18 for part of the run, from another session). Peaks against
  `spec-112-verify.toml`: mono `develop` 0.786 to 0.798 on the warped bodies (Q3 577 to
  456 MB), every other row 1.000.

### Watch-outs

- **`crop_and_orient_from_active_into` assumes stride `aw`.** The identity arm of
  `warp_framed_into` must copy from the strided view itself (AC3's identity cases catch
  it; the prototype's first cut did not).
- **The fix still needs the whole plane** (its 3 × 3 neighbourhood reaches the border);
  only the `ActiveArea` is normalised in place. Pixels outside it stay raw and are never
  read by the warp (the taps are clamped into the `ActiveArea`).
- **The overflow branch** of `needed_scratch` becomes unreachable on 64-bit for the mono
  develop (`P` and `A` fit `u64` for any `u32` dimensions); keep the checked arithmetic
  and its typed error for 32-bit targets.
- **Measure on rounds, not one sweep** (signal `single-perf-sweep-cannot-judge-a-thin-time-ceiling`),
  and start both binaries from links of equal length (the harness does it).

## Expected Deliverables

- Code changes implementing SPEC-120's Acceptance Criteria, the failing-tests diff applied
  and passing, the moved assertions and doc text, the `CHANGELOG` entry.
- `reports/perf/spec-120.toml` (the full sweep) and the rounds output in the handback.
- A PR against `main` from `feat/spec-120-mono-fused-warp`, its description per AGENTS.md
  §13: this handoff, SPEC-120, STAGE-041, PROJ-006, `DEC-101`, `DEC-095`, `DEC-060`; any
  new `DEC-*`; provenance "none — no new algorithm"; oracle: the mono develop's pins, the
  red-proof mutants.

## Out of Scope

- A threaded develop (SPEC-121 candidate), the developed mix's scratch, the colour develop.
- Copying only the `ActiveArea` for the fix (changes the fix at the edge).
- Changing `apply_warp_into`.
- Any output change or version bump.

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

- **Branch / PR:** `feat/spec-120-mono-fused-warp`, PR 456 (https://github.com/jysf/irradiance/pull/456)
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** yes. Every number below is from this build, on
  Mac16,8 (M4 Pro), release, the corpus at
  `~/PSeven/experiments/crustimg_redo_plus/images`.
- **Commits:** `5af15b7` the failing tests (the design's diff, applied unchanged);
  `e0bfe47` the change, its doc text and the CHANGELOG entry; `c8622b8` rustfmt of
  the design's tests (whitespace and trailing commas only, checked by diffing the
  diff with both removed); then the report, this handback and the timeline.
- **Red first.** With only the tests applied: eight integration tests failed
  (`scratch_len_per_case_and_alpha`, `scratch_len_on_a_hostile_header_is_checked`,
  `a_scratch_of_the_released_length_is_refused_with_the_new_one`,
  `wrong_length_scratch_is_refused_before_any_write`, `scratch_len_on_held_files`,
  `develop_with_into_allocates_once`, `ac4_held_files_match_the_oracle_and_the_digests`,
  `mono_scratch_len_is_p_with_the_fix_and_a_with_the_warp_alone`); the lib's unit
  tests did not compile (E0061, the stride argument); `the_fused_mono_warp_holds_mains_pins`
  was green (it pins `main`). Log in the notes folder,
  `spec-120-build-red-on-branch.txt`.
- **The change.** `RadialMap::with_stride` (crate-private). `warp_framed_into` takes
  the stride; its map and identity arms share one row walk (`framed_walk`, a
  generic over a per-row value and a per-pixel read, so each arm is monomorphised
  and the hot loop has no branch), and the identity reads the strided view itself.
  `normalize_active_area_in_place_for` dispatches the same four `(Blacks, gains)`
  closures to a row loop that reads and writes each `ActiveArea` sample at its raw
  index with `(raw_x, raw_y)`. `run_passes`' two warp arms call neither
  `apply_warp_into` nor the gather; `layout_len` is `A` and `P`. The gather
  `crop_and_orient_from_active_into` is now `#[cfg(test)]`: its only caller left
  is the framed warp's test oracle `warp_then_gather`.
- **Green.** `just test` with the corpus: 1,199 passed, 0 failed (lib 295,
  `develop_scratch` 14, `develop_scratch_alloc` 14, `developed_mix` 26,
  `mono_fused_warp` 4, the alloc re-run included). `just lint-ci`, `just fmt-check`,
  `just doc-check` (0 rustdoc warnings), `just lint-no-allow`, `just wasm-check`,
  `just validate`, `just cost-audit`, `just decisions-audit` (0 structural errors):
  all pass. `just fuzz-develop 630`: 18,746,042 runs in 631 s, no crash.
- **Mutants** (a scratch worktree of the branch, `git checkout` after each, never
  in `src/`; lib `framed_warp` tests plus `mono_fused_warp`, `develop_scratch`,
  `develop_scratch_alloc`, corpus set):
  - M1, the fix arm at stride `aw`: red on `the_fused_mono_warp_holds_mains_pins`,
    `scratch_output_matches_the_pins`, `output_does_not_depend_on_scratch_contents`,
    `each_case_equals_its_composition_from_public_parts`. AC3 does not see it (it
    tests `warp_framed_into` directly; the stride choice is in `run_passes`).
  - M2, the view from `left` only, and from `top·W` only: each red on the pins
    test and `each_case_equals_its_composition_from_public_parts`.
  - M3, `(ax, ay)` to the level closure: red on the pins test.
  - M4, the whole plane normalised: no test fails, as the spec predicted
    (equivalent; the border is never read).
  - M5, the identity arm through the `aw` gather (the gather's `#[cfg(test)]`
    lifted so the mutant compiles): red on
    `framed_warp_reads_the_active_area_in_place_at_the_plane_stride`.
  - M6, `layout_len` at `2A`, and at `P + A`: red on the AC2 tests
    (`mono_scratch_len_is_p_with_the_fix_and_a_with_the_warp_alone`,
    `scratch_len_per_case_and_alpha`, `scratch_len_on_held_files`,
    `scratch_len_on_a_hostile_header_is_checked`,
    `a_scratch_of_the_released_length_is_refused_with_the_new_one`,
    `develop_with_into_allocates_once`; `P + A` also
    `wrong_length_scratch_is_refused_before_any_write`).
  - M7, the fix arm into a separate `[P, P + A)` at stride `aw`, with the length:
    red on the same seven length tests only; every pin green, as the spec
    predicted (output-equivalent).
  - M8, the scratch check `<`: red on `wrong_length_scratch_is_refused_before_any_write`,
    `a_scratch_of_the_released_length_is_refused_with_the_new_one`,
    `scratch_develop_allocates_nothing`.
  Summary in the notes folder, `spec-120-build-mutants.txt`.
- **AC6, the corpus sweep** (`spec-120-design-sweep.rs.txt` copied to `examples/` in
  two scratch worktrees, `main` `23234b5` and the branch, never committed): 1,984
  lines a side; every digest (1,004) and refusal (324) line identical; every line
  but `SCRATCHLEN` byte-identical; 96 `SCRATCHLEN` lines differ, all
  `mono_luma_*` at `warp_alpha` 1, 0.5 and 0.37, both framings, orientation on and
  off, on the eight warped files: Q2 and Q2 Monochrom ×3 to 47,443,968, Q3 and SL3
  to 60,496,384 (`P`), Pixel 7 Pro to 11,350,968 and Pixel 3a to 12,192,768 (`A`).
  No mix line differs. Diff in the notes folder, `spec-120-build-sweep-diff.txt`.
- **AC7, peaks** (`reports/perf/spec-120.toml`, one full sweep at the defaults from
  `c8622b8`, 477 s, load 6.2 at the start from macOS indexing daemons and 3.9 at
  the end, exit 0 against the baseline, every digest equal), against
  `spec-112-verify.toml`: mono `develop` Q2 0.798, Q3 0.790, SL3 0.786, Q2
  Monochrom 0.798, Pixel 7 Pro 0.786 (ceiling 0.84); M11 `develop` 1.000; every
  other row at most 1.002 (ceiling 1.02). Q3 577.1 to 456.1 MB. Highest time row
  1.063 (Q2 `unpack`, untouched; sanity bound 1.10).
- **AC8, rounds** (`just perf-bench --rounds 5 --against` `main` `23234b5`'s
  `perf-bench` built in a scratch worktree with its own `target/`, `--entry
  develop`, one body per run, 14:15 to 14:35, load 2.1 to 4.1, none of my own jobs
  running; median-of-bests, branch over `main`; no SLOW-CHILD, every child's
  digest equal):
  - mono `develop`: Q3 0.662 [401.4–416.5 vs 607.8–642.2 ms, disjoint], Q2 0.662,
    SL3 0.646, Q2 Monochrom 0.662 (ceiling 0.72); Pixel 7 Pro 0.878 (ceiling 0.93);
    M11 1.029 [87.6–89.2 vs 85.0–88.6, overlapping] (ceiling 1.04).
  - `developed_mix` / `developed_mix_scratch`: Q3 0.995 / 1.000, Q2 0.999 / 0.996,
    SL3 1.000 / 0.998, Pixel 7 Pro 1.001 / 1.003, M11 0.998 / 0.997 (ceiling 1.04).
  Output in the notes folder, `spec-120-build-rounds-output.txt`.
- **Versions.** `DEVELOP_VERSION` `"9"` and `MONO_MIX_VERSION` `"1"` unchanged; no
  output changed.

### Cost self-report

- **Tokens (total):** 12,554,004 (a floor: measured live after the PR opened, before the CI wait)
- **Estimated USD:** 63.76 at list rate with no cache discount (5 and 25 USD per million), as the build brief asked; 9.13 per component under `docs/cost-tracking.md` "Pricing" (cache reads 0.1x, 1-hour writes 2x)
- **Duration (minutes):** 72 (first to last transcript line at measurement)
- **Source of the number:** this session's own transcript (`8be6110c-…jsonl`, the
  scratchpad's session id), per `docs/cost-tracking.md` "Measuring a cycle":
  deduplicated by `message.id`, largest `output_tokens` per message, input + cache
  creation + cache read + output. Taken while the session was live, so a floor.

### Drift and new artifacts

- **New decisions emitted:** none (`DEC-101` stays proposed until the ship).
- **Deviations from spec:**
  - `crop_and_orient_from_active_into` is `#[cfg(test)]` now (no non-test caller
    remains); the spec did not say what to do with it. Its doc says it is the
    framed warp's test oracle.
  - The design's test files were not rustfmt-clean; a separate commit formats them
    (no value or assertion changed).
  - `warp_framed_into` keeps its `out_height` parameter (as `_out_height`) so the
    spec's signature and the tests' calls hold; the walk needs only the width.
- **Follow-up work identified:**
  - none new. SPEC-121 (threaded develop) can band `normalize_active_area_in_place`
    and `framed_walk` by rows as written.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Very little. The fate of the now-unused gather was not stated, and M1's
   distinguishing test is listed as "AC3 and AC1" though only AC1 (and the other
   develop pins) can see it, since AC3 calls `warp_framed_into` directly.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That the design's failing tests should be committed rustfmt-clean (or that
   the build may format them in its own commit); `just fmt-check` would fail on
   them as written.

3. **If you did this task again, what would you do differently?**
   — Write the mutant patches against a test-only helper with its `cfg` in mind
   from the start (M5 first failed to compile), and run `cargo fmt` before the
   test commit so the formatting lands with the tests.
