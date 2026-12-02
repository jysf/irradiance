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
  id: HANDOFF-229
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-01
  status: completed                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-113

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
  status: completed                     # completed | blocked | rejected
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 13217435               # REAL combined count — what cost-audit reads
  estimated_usd: 9.96              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 110
  branch: verify/spec-113-perf-rounds
  pr: null
  completed_at: 2026-12-01               # YYYY-MM-DD
  notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript 73d7c1e4-810b-4180-bae2-5cb05d0bdfb4.jsonl (73 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 148 + cache-creation 191,678 (all 1-hour) + cache-read 12,962,990 + output 62,619, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp plus the commit. The PR and CI wait come after."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-229: Perf harness alternating rounds and slow-child re-runs

## Delegation Summary

`claude-opus-5` (acting as architect, the PROJ-006 orchestrator) hands `SPEC-113`
to a cold `claude-opus-5-5` session (acting as verifier) for the **`verify`** cycle of the
build in PR 418 (`feat/spec-113-perf-rounds`, HANDOFF-227's handback).

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-113-perf-harness-alternating-rounds-and-slow-child-re-runs.md`, judged as designed (PR 417).
- **Build handback:** `HANDOFF-227` (15 mutants, the AC1 sweeps, AC9's live check, the forced slow child and the red digest gate).
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `DEC-091` items 7 to 9 (proposed amendment) — the round plan, the 1.20x slow-child rule with two replacements, the digest gate across binaries, a default sweep unchanged.
- `DEC-091` items 1 to 6 — one child per row, best of five, time never fails a run.

### Constraints that apply

- `oracle-must-be-shown-red`.
- The `-PB` Q3, M11 and SL3 carry no licence: no report from them is committed and no CI test may need them.

### Prior related work

- `HANDOFF-227` — the build.
- `PR 418` — https://github.com/jysf/irradiance/pull/418
- `SPEC-114` — relies on this mode to judge its time ceilings (0.87x single-thread, 0.88x threaded).

## Expected Deliverables

### The verify contract

You are **not** the agent that implemented this. Review it cold.

- Every acceptance criterion, one by one; a default sweep byte-for-byte unchanged (main's and
  the branch's sweeps run by the verifier); every committed report still parses and checks.
- The rounds semantics at their edges: alternation, the median of an even count, the exact
  1.20x boundary, whether the fastest child can be re-run, a replacement slow again or the new
  fastest, every child slow but one, `--rounds 1` with `--against`, a row in one binary only,
  a missing or non-executable `--against`, touching ranges, a bad digest in a replacement.
- A real main-versus-main and branch-versus-main run with the load recorded; whether SPEC-114's
  ceilings can be read from the output unambiguously.
- Own mutants, crash-safe in a scratch copy; all gates.
- Fix what you find with tests on the verify branch; open the verify PR against the build
  branch. Output exactly ONE of: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- SPEC-114 (the colour warp hoist), a CI time gate, a new baseline.
- PROJ-007 and PROJ-008 files.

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

### Execution notes

- **Branch / PR:** `verify/spec-113-perf-rounds`, PR_LINK (base `feat/spec-113-perf-rounds`, PR 418)
- **Completed at:** 2026-12-01
- **All acceptance criteria met?** yes, AC1 to AC10, each checked independently. One defect
  outside the ACs was found and fixed on this branch (V-1 below).
- **For `verify`:** ✅ APPROVED (at the verify branch head), with the V-1 fix included.

**V-1, a defect, fixed here: the `--against` ratio carried a bias from the length of the
binary's path.** A self-versus-copy run (the same bytes, `cp` of this branch's binary) gave
Pixel `colour_f32` 0.954, disjoint: every `against` child 402 to 404 ms, every `self` child
384 to 386 ms, in both spawn positions, so it follows the binary, not the order. Copies at
paths of 198 and 202 characters gave 0.942 to 0.953 (disjoint, on every repeat); 206 to 262
gave 0.993 to 1.006; a symlink of self's path length (143) to the very copy that read 0.946
gave 0.998 to 1.001. A child's start path is on its initial stack (`argv[0]` and the
kernel's executable path), so its length shifts the stack's alignment. Alternation cannot
cancel that, and SPEC-114 judges ratios against 0.87x and 0.88x ceilings and a 1.04x guard
from a `main` binary that the caller keeps at any path. **Fix:** with `--against`, the parent
links both binaries into one per-process directory beside its own executable
(`perf-bench-rounds-<pid>/this-perf-bench` and `that-perf-bench`, equal lengths), spawns
every timed child of both through them, and removes them after the last child. Load
children and a sweep without `--against` still use the executable's own path, so a default
sweep is unchanged. Pure helper `spawn_links` and `SPAWN_LINKS` in
`tests/support/perf_bench.rs`; `link_both` in the example; a sentence in `DEC-091` item 7.
After the fix the same copies gave 0.997 to 1.008, never disjoint (two passes each, plus
main at 0.991). Test `both_binaries_start_from_paths_of_the_same_length` (it does not
compile on the build branch); its mutant (unequal names) is red.

**AC1, a default sweep unchanged.** Ran myself: `origin/main` 2cf471c in its own scratch
worktree, then this branch (the build's head ac81688), full `just perf-bench` at the
defaults, both exit 0 against the baseline. The stderr child lines with numbers masked are
identical (63 = 6 load + 57 entry children, same order); the TOML key sequence is
identical (no `rounds`, `against`, `children` or `[[versus]]`); every value other than the
time and peak figures and `built_from` is identical (57 digests, sizes, settings). After the
V-1 fix, a Pixel-only default sweep of both again gave identical child lines (12) and TOML
apart from times, peaks and `built_from`. A scratch test read all six committed
`reports/perf/*.toml` with the branch's reader: 66 records each, 0 baseline and 0 partner
mismatches. `a_default_sweep_writes_todays_toml` and `every_committed_report_still_parses`
pass.
**AC2 to AC8:** the tier-A tests pass and each was mutated (below). AC8's missing path and a
directory exit 2 before any child (run against the built example).
**AC9** (re-run, load 3.5 to 2.5, my jobs idle): Q2 `develop` 0.998, `developed_mix` 1.000,
`developed_mix_scratch` 0.999; Pixel `colour_u16` 0.998, threaded 1.000; exit 0, no slow
child, every digest equal. The red digest gate was re-shown end to end through a stand-in
`--against` script (below). **AC10:** below.

**Edge cases, end to end** (a stand-in `--against` script running `main`'s binary and
editing its child line per mode; `spec-113-verify-against-wrapper.sh.txt` in the notes
folder), Pixel `colour_u16`, `--runs 1`:
- a slow child (1.5x) whose replacement has a bad digest: `SLOW-CHILD ... against round 1
  1.512x`, the replacement ran, `DIGEST MISMATCH ... (against replacement 1)`, exit 1;
- a replacement slow again (1.4x): both flagged, statistic over the other two, exit 0;
- a replacement that becomes the new fastest (0.78x): the rule re-applied, all three
  originals flagged, the statistic rests on the replacement alone, no further re-run, exit 0
  (as the spec says; the flags are printed, so a reader sees it);
- every child slow but one (4 of 5): two replacements, the first two found, exit 0;
- `--rounds 1 --against`: one child each, `against` first, rounds keys written, exit 0;
- a row the `--against` binary refuses: its children fail with their message, the row prints
  `no children`, exit 1;
- `--against` a missing path or a directory: exit 2 before any child; a file that is not
  executable passes the check, every `against` child fails (`exit status 126 with no
  message`) after the `self` children ran, exit 1 (follow-up F-1).
Tier-A tests added for the boundary off round numbers (`[5, 6]`, `[999, 1199]`,
`[1001, 1201]`, nanosecond scale), the fastest never slow or replaced (every list of up to
four over six values), every child slow but one, single-value touching ranges, `--rounds 1`
with `--against` and the ratio's direction, a row with children of one binary only, and
the reader refusing a `children` count that is not the list's length.

**Real runs, branch against main** (`--rounds 5`, the same library code; load at the start
and end of each):
- AC9 rows above (load 3.5 to 2.8).
- Before the V-1 fix, `--entry colour` over all six bodies (20 rows, 2,284 s, load 3.1 to
  5.2): Leica single-thread 0.997 to 1.003, threaded 0.998 to 1.005, M11 0.998 to 1.001,
  Pixel `colour_u16` 1.001 and threaded 1.000, 0.996; Pixel `colour_f32` 0.981 with the
  `against` range 385.3 to 405.3 (the path bias in part). None disjoint, no slow child, no
  mismatch, exit 0.
- After the fix, `--entry colour` on Q3 then Pixel (load 4.6 to 6.7, not my jobs): Pixel
  `colour_u16` 0.997, `colour_f32` 1.002 (range 385.1 to 387.7 against, the bias gone),
  threaded 1.002 and 1.000; Q3 `colour_u16` 1.005, `colour_f32` 1.010, threaded 0.973 and
  1.011, with wide threaded ranges (581 to 668 ms) under that load. None disjoint, no slow
  child, exit 0. SPEC-114 should time on a quiet machine: under load 6 the Q3 threaded
  rows move about 3 %, against a margin of about 4 % below 0.88x.
SPEC-114's reading: each row prints both medians, the ratio to 3 decimals, both ranges,
`disjoint` and the slow children, one line per row, so 0.87x and 0.88x are read straight
off the `ratio` column, and the main-versus-main spread on the Leica rows (within 0.5 %) is
small beside the expected 0.82 to 0.84. Without the V-1 fix a 5 % bias that depends on where
the caller keeps `main`'s binary could have moved a row across a ceiling or the 1.04x guard.
`--entry colour_u16` also matches the threaded row; each prints separately.

**Mutants.** My own 27 on `tests/support/perf_bench.rs`, run in a scratch worktree, against
the build's tests (`spec-113-verify-mutants.py.txt`, output in
`spec-113-verify-mutants-output.txt`): 23 red at once. V5 (`limit + 1`) is equivalent: the gap
`100 best - 120 fastest` is always a multiple of 20. V11 (the range minimum over all
children) is equivalent: the fastest child is never slow. V25 (rounds mode ignoring
`--against`) survived, now red by `one_round_against_runs_the_against_binary_first`. V26
(the reader dropping the `children` count check) survived, now red by
`a_children_count_that_disagrees_with_the_list_is_refused`. Red, each with its killing test:
V1 x121 and V2 x119 and V3 a saturating u64 product (`a_child_over_1_20x_the_fastest_is_slow`);
V4 the first child as fastest (that and `slow_children_get_at_most_two_replacements`); V6 a
cap of 3, V7 a cap of 1 (`slow_children_get_at_most_two_replacements`); V8 median index
`(len + 1) / 2` (three tests); V9 no sort, V10 the range maximum over all children
(`the_statistic_is_the_median_of_the_non_slow_children`, `versus_ratio_ranges_and_disjoint`);
V12 the ratio of minima, V13 disjoint one way only, V14 disjoint over the full ranges
(`versus_ratio_ranges_and_disjoint`); V15 no load child for a body without rows, V16
alternation inverted (`the_round_plan_alternates_the_first_binary`); V17 a default of 3
with `--against`, V18 `--against` overriding an explicit `--rounds`, V19 `--rounds 0`
accepted, V20 a directory accepted (`rounds_and_against_arguments`); V21 the digest
reference the first child of any binary (`a_differing_child_digest_is_a_named_mismatch`);
V22 the merged median from the first child, V23 `slow_children` always written, V24 the
ratio written with Display, V27 `against` never written
(`rounds_fields_and_versus_tables_round_trip`). The build's 15 re-run with the new tests:
15 red. The V-1 fix's mutant (unequal link names): red. Example wiring has no tier-A reach;
it was exercised by the live runs above.

**Gates** (after the fix): `just lint-ci`, `lint`, `fmt-check`, `doc-check`,
`lint-no-allow`, `wasm-check`, `semver-check`, `decisions-audit` all exit 0; `just test`
with the corpus 1,142 passed, 0 failed; `validate` and `cost-audit` below.
`git diff --stat origin/main -- src/` is empty.

### Cost self-report

- **Tokens (total):** 13,217,435 (a floor)
- **Estimated USD:** 9.96
- **Duration (minutes):** 110
- **Source of the number:** harness report (this session's transcript, a floor; see `notes`)

### Drift and new artifacts

- **New decisions emitted:** none; `DEC-091` item 7 (proposed, accepted at ship) gains one
  sentence: with `--against` both binaries start from equal-length symlinks.
- **Deviations from spec:** the V-1 fix changes how `--against` children are started
  (through links); the spec said they get "exactly the `--child` arguments" (still true) and
  did not name the path. Nothing in a default sweep changes.
- **Follow-up work identified:**
  - F-1 (XS): `check_against` accepts a file that is not executable; the run then wastes the
    `self` children and exits 1. Checking the execute bit up front would make it exit 2.
  - F-2 (XS, cosmetic): a row with `self` children but no `against` ones prints
    `no children` in the rounds table.
  - For SPEC-114: run the ceilings with this branch's harness (the fix); `--entry` is a
    substring match.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The brief named the build branch `claude/determined-mclean-147270`; it is
   `feat/spec-113-perf-rounds`. Nothing in the spec itself.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — A rule that two binaries compared by time must start from paths of equal length.
   `DEC-091` item 7 now says it.

3. **If you did this task again, what would you do differently?**
   — Run the identical-binary control (self against a copy of itself) first: it found the
   only defect in a few minutes, and main against main could not show it, because its
   bias depends on the path.
