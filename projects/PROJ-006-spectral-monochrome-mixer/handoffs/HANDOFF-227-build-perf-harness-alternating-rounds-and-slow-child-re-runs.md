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
  id: HANDOFF-227
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-01
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 9566735            # REAL combined count — what cost-audit reads
  estimated_usd: 8.01              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 33
  branch: feat/spec-113-perf-rounds
  pr: https://github.com/jysf/irradiance/pull/418
  completed_at: 2026-12-01         # YYYY-MM-DD
  notes: "A FLOOR measured over transcript 2d6c7581-d463-43da-a55f-f1e8ed2444fd.jsonl just before the handback commit (52 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 108 + cache-creation 183,088 (all 1-hour) + cache-read 9,322,767 + output 60,772, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is first-to-last transcript timestamp plus the commit. The PR, CI watch and report that follow are not counted."
  synced_at: 2026-12-01
---

# HANDOFF-227: Perf harness alternating rounds and slow-child re-runs

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-113` to `claude-opus-5` (acting as
implementer) for the **build** cycle. `just perf-bench` gains `--rounds N` and
`--against PATH`: N children per row, alternating with another `perf-bench` binary, a
slow-mode child (best above 1.20x its row's fastest) flagged, excluded from the median and
re-run, and a versus table of median ratios, ranges and disjointness, with a digest gate
across both binaries (the `DEC-091` amendment, items 7 to 9). Tooling only: no `src/`
change, and a default sweep is byte for byte as today.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-113-perf-harness-alternating-rounds-and-slow-child-re-runs.md`
  (the acceptance criteria, the failing tests, the rule-clause map and the mutants are the
  contract)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The by-hand protocol it replaces** (outside the repo, notes folder
  `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/`):
  `spec-112-verify-rounds.sh.txt`, `spec-112-verify-rounds-output.txt`,
  `spec-110-verify-findings.md` (the slow mode).

### Decisions that apply

- `DEC-091` — the harness: one child per measurement, best of 5, the OS peak, the digest
  gate, time never fails. Its items 7 to 9 (proposed by this design, accepted at ship) are
  what this spec builds.
- `DEC-010`, `DEC-023` — no new dependency (the `toml` dev-dependency is already there).
- `DEC-009` — the panic-free lints apply to `tests/support/` and the example too.

### Constraints that apply

- `oracle-must-be-shown-red` — the rule's mutants red on named fixtures; the digest gate
  across binaries shown red live (AC9).
- `no-new-top-level-deps-without-decision`, `#![forbid(unsafe_code)]` — none.

### Prior related work

- SPEC-107 (PRs 386 to 389) — the harness and the baseline.
- SPEC-111 and SPEC-112 — the alternating rounds this builds in.

### Facts the design measured (2026-12-01)

- In the 1,064 children of the six rounds outputs in the notes folder (SPEC-111 design,
  build, verify; SPEC-112 design, verify; SPEC-114 design), the ratio of each child's best
  to its (binary, body, entry)'s fastest: above 1.02x 211, above 1.04x 34, above 1.06x 14,
  above 1.08x 8, above 1.10x 5, above 1.15x none (max 1.127x, a threaded row in a round
  that started at load 11.9). SPEC-110's verify saw the slow mode at 1.25x to 1.35x.
  Hence the 1.20x rule.
- `parse_results` (`tests/support/perf_bench.rs:372`) ignores unknown keys and tables, so
  the new fields keep every committed report readable and a new report readable by an old
  reader.
- The child line and `--child` arguments have not changed since SPEC-107, so `main`'s
  binary at any later commit works as `--against`.

### Watch-outs found at design

- **AC1 is byte for byte.** Gate every new key on `rounds > 1 || against.is_some()`. Keep
  the default path's spawn order exactly as today (the load child first per body).
- **The rule is integer** (`u128`), strictly greater, against the fastest child of the same
  binary and row, never the median and never the other binary's children.
- **Replacements run after the last round**, at most two per binary and row; apply the rule
  again over all children.
- **The digest gate spans both binaries and every child,** replacements included.
- **AC9 needs a quiet machine** and `main` built in its own scratch worktree with its own
  `target/`; record the load. Its red proof uses a perturbed copy of the binary in a scratch
  worktree; never commit it.
- The `-PB` bodies have no licence. Commit no report from them in this spec.
- Commit-message bodies must be plain prose with no code tokens. The push ruleset rejects
  backticks, arrows and flags; reword rather than retry.

## Expected Deliverables

- The `tests/support/perf_bench.rs` and `examples/perf-bench.rs` change implementing the
  `DEC-091` amendment; `USAGE` naming the two flags.
- The failing tests in the spec passing; each pre-registered mutant shown red by a
  temporary patch (the failing test named in the handback).
- AC9's live check: the versus tables, the load, any slow child, and the red proof's
  mismatch line, pasted into the handback as text.
- The STAGE-041 Design Notes line "Measure before and after" naming the mode (one
  sentence).
- `just test` (with the corpus), `just lint-ci`, `just fmt-check`, `just doc-check`,
  `just lint-no-allow`, `just validate`, `just cost-audit` and `just decisions-audit` green;
  `git diff --stat origin/main -- src/` empty. A PR against `main` from
  `feat/spec-113-perf-rounds`, referencing HANDOFF-227, SPEC-113, STAGE-041, PROJ-006 and
  DEC-091.

## Out of Scope

- Any `src/` change, any change to a default sweep's numbers, children or file.
- Detecting slow mode in a single sweep; diagnosing its cause.
- Building the `--against` binary for the caller.
- A CI time gate, statistics beyond median, range and disjointness, a new dependency.
- SPEC-114 (the colour warp's hoist), which is built after this ships and uses its mode.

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

- **Branch / PR:** `feat/spec-113-perf-rounds`, https://github.com/jysf/irradiance/pull/418
- **Completed at:** 2026-12-01
- **All acceptance criteria met?** yes. Every AC below was checked; AC9's numbers are pasted
  as text (no `-PB` report committed).

**What was built.** `tests/support/perf_bench.rs` gains `--rounds N` and `--against PATH`
(`Options.rounds`, `Options.against`, `USAGE`; 1 round by default, 5 with `--against`, an
explicit `--rounds` wins), and pure helpers: `round_plan` (`Step::Load` / `Step::Child`),
`slow_children` (`u128`, `best * 100 > fastest * 120`), `replacements` (first two, in
order found), `row_stat` (median index `len / 2` of the non-slow, with range), `disjoint`,
`versus_row`, `child_digest_mismatches` (reference = this binary's first child),
`merge_children` (best the smallest, its median, peaks the largest), `check_against`, and
the `Report` / `RoundsData` writer and reader (`write_report`, `parse_report`).
`write_results` is now `write_with(results, None)`, so every new key hangs off rounds data.
`examples/perf-bench.rs` collects the rows first (n/a ones too), runs the plan, runs the
replacements after the last round, prints `SLOW-CHILD` lines, applies the digest gate
across every child of both binaries, prints the rounds section and writes the report.
`--against` that is not a file exits 2 before any child. The STAGE-041 Design Notes'
"Measure before and after" bullet names the mode.

**AC1, a default sweep unchanged.**
- `a_default_sweep_writes_todays_toml` compares with a literal that `origin/main` 2cf471c's
  own `write_results` was shown to give (the same test body run in a scratch worktree of
  main: pass). One child merges to exactly the default record.
- `every_committed_report_still_parses`: the six `reports/perf/*.toml` give the same
  records with today's reader and the new one, and no rounds data.
- Local default sweeps at the defaults (`just perf-bench`'s binary, all six bodies), main
  2cf471c then this branch's head 8ed436a, one after the other (load 7.4 at the start, 5.7
  between, 24 at the end from other sessions; time not judged): both exit 0 against the
  baseline; the stderr lines with numbers stripped are identical (the same load and entry
  children in the same order, 6 load and 57 entry children); the TOML key sequence is
  identical (66 `[[result]]`, no `rounds`, no `[[versus]]`); every body, entry,
  applicable flag, digest, dst and scratch size and setting is identical; the stdout
  table differs only in the baseline path and timing figures.

**AC9, the live check** (main 2cf471c's `perf-bench` built in its own scratch worktree as
`--against`; this branch's head 8ed436a as self, same library code; started at load 4.03,
ended 3.09; none of my other jobs running):

```
--rounds 5 --against <main> --no-baseline --body LEICA-Q2/ --entry develop  (258.5 s, exit 0)
| body | entry | self median ms | against median ms | ratio | self range ms | against range ms | disjoint | slow |
| LEICA-Q2/L1000750.DNG | develop               |  465.6 |  465.7 | 1.000 | 457.9-472.8   | 458.3-471.3   | false | none |
| LEICA-Q2/L1000750.DNG | developed_mix         | 1768.8 | 1768.7 | 1.000 | 1757.7-1777.4 | 1756.6-1777.8 | false | none |
| LEICA-Q2/L1000750.DNG | developed_mix_scratch | 1755.9 | 1765.4 | 0.995 | 1751.6-1775.4 | 1754.5-1771.9 | false | none |
--rounds 5 --against <main> --no-baseline --body PIXEL --entry colour_u16  (35.5 s, exit 0)
| GOOGLE-PIXEL-7-PRO/... | colour_u16          | 384.2 | 384.8 | 0.998 | 383.9-384.7 | 383.6-385.6 | false | none |
| GOOGLE-PIXEL-7-PRO/... | colour_u16_threaded |  54.3 |  54.2 | 1.001 | 54.1-54.3   | 54.0-54.4   | false | none |
```

Every ratio within [0.97, 1.03], every range overlapping, every digest equal, no slow child.
(`--entry develop` also matches the two developed-mix rows; `colour_u16` also matches its
threaded form.)

**Forced slow child** (a scratch copy of the branch, a temporary patch that calls the entry
twice per timed run in the first child to find a marker file; never committed), as
`--against`, `--rounds 3`, Pixel `colour_u16`, load 9.6 from my own build just before:

```
perf-bench: ... colour_u16 best 384.3 ms peak 106.1 MB (against replacement 1)
perf-bench: SLOW-CHILD GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng colour_u16 against round 1 2.004x the fastest (769.8 ms against 384.1 ms)
| colour_u16 | 383.0 | 384.3 | 0.997 | 382.1-388.2 | 384.1-385.8 | false | self: none | against: 0 |
against_child_best_ns = [769765292, 384105166, 385765458, 384265333], against_slow_children = [0]
```

Exit 0: a slow child never fails a run.

**Digest gate red** (the same scratch binary with its child digest XOR 1, `--rounds 2`):

```
perf-bench: DIGEST MISMATCH GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng colour_u16 expected 21dfc243670b020e got 21dfc243670b020f (against round 1)
perf-bench: DIGEST MISMATCH GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng colour_u16 expected 21dfc243670b020e got 21dfc243670b020f (against round 2)
perf-bench: DIGEST MISMATCH GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng colour_u16_threaded expected 21dfc243670b020e got 21dfc243670b020f (against round 1)
perf-bench: DIGEST MISMATCH GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng colour_u16_threaded expected 21dfc243670b020e got 21dfc243670b020f (against round 2)
EXIT 1
```

**Mutants** (each a temporary patch in a scratch worktree of the branch, reverted by git;
script in the notes folder as `spec-113-build-mutants.py.txt`). All 15 red:
1. threshold 1.15x: `a_child_over_1_20x_the_fastest_is_slow`
2. `>=` for `>`: `a_child_over_1_20x_the_fastest_is_slow`
3. ratio against the median: `a_child_over_1_20x_the_fastest_is_slow` (+2 more)
4. the f64 rule: `a_child_over_1_20x_the_fastest_is_slow`
5. no cap on replacements: `slow_children_get_at_most_two_replacements`
6. the statistic over all children: `the_statistic_is_the_median_of_the_non_slow_children` (+2 more)
7. the first binary not alternating: `the_round_plan_alternates_the_first_binary`
8. digest compared within a binary only: `a_differing_child_digest_is_a_named_mismatch`
9. peak of the fastest child: `rounds_fields_and_versus_tables_round_trip`
10. (extra) ratio inverted: `versus_ratio_ranges_and_disjoint`
11. (extra) touching ranges disjoint: `versus_ratio_ranges_and_disjoint`
12. (extra) median index `(len - 1) / 2`: `the_statistic_is_the_median_of_the_non_slow_children`
13. (extra) load child every round: `the_round_plan_alternates_the_first_binary`
14. (extra) rounds key in a default file: `a_default_sweep_writes_todays_toml`
15. (extra) replacement order reversed: `slow_children_get_at_most_two_replacements`

**Gates.** `just test` with the corpus (1,135 passed, 0 failed), `just lint-ci`, `just lint`,
`just fmt-check`, `just doc-check`, `just lint-no-allow`, `just wasm-check`,
`just semver-check` (no semver update required), `just validate`, `just cost-audit`,
`just decisions-audit`: all exit 0. `git diff --stat origin/main -- src/` is empty.

### Cost self-report

- **Tokens (total):** see `handback.tokens_total` (a floor, measured before the commit)
- **Estimated USD:** see `handback.estimated_usd`
- **Duration (minutes):** see `handback.duration_minutes`
- **Source of the number:** this session's transcript, per `docs/cost-tracking.md`
  "Measuring a cycle" (one line per message.id, largest output_tokens; no subagents).

### Drift and new artifacts

- **New decisions emitted:** none (DEC-091 items 7 to 9 stay proposed, accepted at ship).
- **Deviations from spec:**
  - AC9 ran this branch from its own worktree (committed head 8ed436a, clean) rather than a
    second scratch worktree of the branch; `main` was in its own scratch worktree with its
    own `target/`, as required.
  - AC8's missing-path exit 2 is tested through the pure `check_against` plus a local run
    (exit 2, the usage line), not by running the built example in a test (an example has
    no `CARGO_BIN_EXE_` path).
  - The digest gate's reference is this binary's first child, so a perturbed `--against`
    names every `against` child and never the `self` ones. The spec left the reference open.
  - Replacement children are labelled `replacement 1`, `replacement 2` (per binary and row)
    in lines; there is no round number for them.
  - No CHANGELOG entry: the handoff does not call for one, and nothing in the crate's API
    changed.
- **Follow-up work identified:** none required. Cosmetic: the rounds section prints the
  slow indices, not the rounds they ran in; the `SLOW-CHILD` lines carry the rounds.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Which child is the digest reference across binaries; I chose this binary's first, so
   a bad `--against` is named as the bad side.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. One fact worth knowing: adding a child can only lower a row's fastest, so a child
   once slow stays slow; the SLOW-CHILD lines are printed once, after the replacements.

3. **If you did this task again, what would you do differently?**
   — Take the AC1 literal from main's writer before writing the test (I did, but only after
   drafting it from memory of the format).
