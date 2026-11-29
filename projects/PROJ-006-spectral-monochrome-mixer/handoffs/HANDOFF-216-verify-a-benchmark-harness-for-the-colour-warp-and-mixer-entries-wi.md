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
  id: HANDOFF-216
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-11-28
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-107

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
  tokens_total: 6817982            # REAL combined count — what cost-audit reads
  estimated_usd: 5.58              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 35
  branch: verify/spec-107-perf-bench
  pr: 388
  completed_at: 2026-11-28         # YYYY-MM-DD
  notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured just before the handback commit over transcript 36797786-22b7-4368-a011-8c683a984c29.jsonl (41 unique message.ids, all claude-opus-5-5, no subagents): input 82 + cache-creation 150,774 (all 1-hour) + cache-read 6,636,851 + output 30,275, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The commit, PR and CI wait come after."
  synced_at: 2026-11-28
---

# HANDOFF-216: A benchmark harness for the colour, warp and mixer entries with a recorded baseline

## Delegation Summary

`claude-opus-5` (acting as architect, the PROJ-006 orchestrator) hands `SPEC-107` to a
cold `claude-opus-5-5` session (acting as verifier) for the **`verify`** cycle of the
build in PR 387 (`feat/spec-107-perf-bench`, HANDOFF-215's handback).

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-107-a-benchmark-harness-for-the-colour-warp-and-mixer-entries-wi.md`, judged as designed (PR 386).
- **Build handback:** `HANDOFF-215` (the baseline, the red-proofs, six fixture mutations, the deviations).
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `DEC-091` (proposed) — the measurement contract: a child per body and entry under `/usr/bin/time`, best of 5 after 1 warm-up, T = 8, OS peak plus the load-child attribution, the digest gate, the baseline file.
- `DEC-088` — the warped colour develop falls back to one thread, which the threaded rows on the Q2, Q3 and SL3 show.
- `DEC-010` — `toml` is a dev-dependency, which is why the logic lives under `tests/support/`.

### Constraints that apply

- `no-new-top-level-deps-without-decision` — no dependency added.
- `no-copyleft-dependencies` — none added.
- `library-not-application` — no `src/` change; the harness is an example.
- The `-PB` Q3, M11 and SL3 carry no licence: only digests, sizes and timings may be committed, and no CI test may need them.

### Prior related work

- `HANDOFF-215` — the build.
- `PR 387` — https://github.com/jysf/irradiance/pull/387

## Expected Deliverables

### The verify contract

You are **not** the agent that implemented this. Review it cold.

- Every acceptance criterion and DEC-091 item, clause by clause.
- Re-run the full sweep and compare every digest, time and peak with the committed baseline.
- Repeat the red-proofs (baseline digest, warm-up, threaded, empty corpus, usage).
- Judge the build's deviations, and check the tests catch real faults by mutation.
- Fix what you find with tests on `verify/spec-107-perf-bench`, and open the verify PR against the build branch.
- Output exactly ONE of: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Any change under `src/`, any optimisation, any new baseline.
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

- **Branch / PR:** `verify/spec-107-perf-bench`, PR 388 (https://github.com/jysf/irradiance/pull/388), against `feat/spec-107-perf-bench` (PR 387).
- **Completed at:** 2026-11-28.
- **For `verify`:** ✅ APPROVED. The harness behaves as the spec and DEC-091 say. The one gap was test coverage, and five tests on this branch close it.
- **All acceptance criteria met?** Yes, each checked independently:
  - **AC1:** my full sweep at the defaults (729 s, exit 0) gave 66 rows: 57 measured and 9 `n/a`. No row errored.
  - **AC2:** all 9 pins hold in the committed baseline and in my sweep: `colour_u16`, `colour_f32` and `developed_mix` on the Q2, Q3 and SL3 equal `DEVELOPED_PINS` (`colour`, `colour_f32`, `mix[0]`). I checked that `mix[0]` is `DevelopOptions::default()` with `LUMA`, which is what the harness runs. All 66 of my digests equal the baseline's.
  - **AC3:** the Q2 `colour_u16` digest changed in a copy of the baseline outside the repo. `just perf-bench --body Q2 --entry colour_u16 --baseline <copy>` exits 1 with exactly one line, `DIGEST MISMATCH LEICA-Q2/L1000750.DNG colour_u16 expected 15fde0a3aad3b450 got 15fde0a3aad3b45e`. The unmutated copy exits 0 at a time ratio of 0.92x, so time does not gate.
  - **AC4:** every measured row has RSS, footprint and load peak. My Q3 `colour_u16` delta minus dst is 486,565,888 B, +0.54 % against 484 MB.
  - **AC5:** my Q3 `colour_u16` best is 4.338 s at 1.063 GB, inside the band. `[settings]` records runs 5, warm-up 1, threads 8 and available_parallelism 14.
  - **AC6:** an empty corpus exits 0 with six `perf-bench: SKIP` lines on stdout. The corpus helper prints six more `SKIP ... MISSING` lines of its own on stderr.
  - **AC7:** `--runs 0`, `--threads 0`, `--runs x`, `--threads -1`, `--frobnicate`, a bare `--runs` or `--out`, and a short `--child` each exit 2 with the reason and the usage line. `--help` exits 0.
  - **AC8:** the TOML parses with `toml` and with Python's `tomllib`. Its result keys are exactly the eleven of item 6, all scalars.
  - **AC9:** the baseline's `built_from` is `854bae6`, clean. Between `854bae6` and the build tip only docs and the baseline changed, so the baseline measures the code under review.
  - **AC10:** `git diff origin/main -- src/ Cargo.toml` is empty. PR 387's 25 checks pass. On this branch `just test` passed 1,076 with 0 failed (with the corpus); `just lint-ci` and `just fmt-check` are clean.
- **Red-proofs, observed by me:**
  - **Baseline digest:** as AC3.
  - **Warm-up:** a temporary patch XORed the last timed run's digest. The Pixel `--entry develop` run exits 1 with `... develop expected 54bfbe883757345e got 54bfbe883757345f (timed run 5 against the warm-up)`, and the same for both mixes.
  - **Threaded:** a temporary patch flipped one middle sample of `colour_u16_threaded`. The Pixel run with `--no-baseline` exits 1 with `... colour_u16_threaded expected 21dfc243670b020e got 0d021466d23d5187`, so the partner gate fires on its own.
  - Both patches were reverted with a checkout.
- **Mutation (no cargo-mutants on this host, so 24 hand mutants of `tests/support/perf_bench.rs`):**
  - The build's 14 tests killed 12. They are the six fixtures the build proved, plus the baseline key, the entry list, the `>= 1` check, the footprint line, the partner gate and the warm-up compare.
  - 12 survived:
    - `--child` with runs and threads swapped (silent: the digests stay equal);
    - `--threads` setting runs, `--body` setting the entry, `--baseline` and `--out` ignored;
    - partners compared across bodies;
    - the delta reversed, the time ratio inverted, the peak ratio taken from time;
    - a digest shorter than 16 digits accepted, and a foreign line prefix accepted.
  - Five new tests in `tests/perf_bench.rs` kill all 12, and all 24 now fail at least one test.

### Sweep against the baseline (same machine, 23:29 to 23:42 EST)

- **Machine state:** 1-minute load 3.3 at the start and 2.3 at the end. The window server, the terminal and the Claude apps were open. No build or test ran during the sweep; the red-proofs and mutants ran after it.
- **Digests:** 66 of 66 equal.
- **Peak RSS:** every row is within ±0.12 % (median ratio 1.000). Footprint tracks RSS within about 1 MB.
- **Best time:** the median ratio is 1.002, from −7.7 % (the Q2 `colour_u16`) to +6.1 % (the Q3 `colour_f32_threaded`).
  - Every row is inside DEC-091's 10 % revisit line, so this is machine noise, not drift. The code is identical.
  - The larger moves are on the 3 to 4.5 s warped colour calls, which show the most run-to-run spread.
- **Q3 headline:**
  - `colour_u16`: 4,338 ms against 4,309 (+0.7 %), 1,062.6 MB against 1,062.0.
  - `developed_mix`: 3,482 ms against 3,418 (+1.9 %), 577.4 MB against 577.5.
  - load: 214.1 MB, unchanged.

### Measurement soundness

- **What `/usr/bin/time -l` reports:** the man page says `-l` prints the rusage structure. A C probe confirmed the figures:
  - A 500 MB `malloc` left untouched reports 1.5 MB max RSS; touched, it reports 501.5 MB. So RSS counts touched pages only, in bytes.
  - Nesting `time` inside `time` gives the same figure, so the time tool's own memory is not in the child's peak.
  - `peak memory footprint` tracks RSS.
- **Is the attribution fair?** On every body the load peak is exactly file size + unpacked plane + about 3 MB of process base (for example, Q3: 90.1 + 121.0 + 3.1 MB). The unpack leaves no transient in the load peak, so `delta − dst − scratch` is the entry's own allocation.
- **One caveat for readers of the absolute peak:** every child holds the whole raw file (`std::fs::read`, 90 MB on the Q3) for the whole measurement. The delta cancels it, but the absolute 1,062 MB includes it. A caller that reads the file the same way pays the same, but one that maps or streams it does not.

### Deviations (judged)

All six of the build's deviations are acceptable:

- **The scratch pair is gated:** AC2 requires it.
- **14 tests, not 12 (19 now):** acceptable.
- **`time_tool` in `[settings]`:** a scalar, and it records how the peak was taken.
- **The hand-written comment header in the baseline:** the data lines are the harness's own output.
- **The load child prints a line, and progress goes to stderr:** the stdout contract still holds.
- **The signed unpack delta:** acceptable.

No unlisted change. The diff touches only the nine files the spec names, plus the spec's own cycle and cost lines and HANDOFF-215. Nothing in CI needs the corpus: `tests/perf_bench.rs` uses manifest strings only, and CI never runs the example. The `-PB`-derived data in the diff is digests, byte sizes and timings only.

**For ship:**
- DEC-091 item 5 names only the threaded pair; it should also name the scratch pair.
- Spec item 6 should list `time_tool`.
- A failure line prints twice: once live during the sweep, and once in the closing summary. That is cosmetic.

### Cost self-report

- **Tokens (total):** 6817982. This is a floor, taken before the handback commit.
- **Estimated USD:** 5.58.
- **Duration (minutes):** about 35, of which 12 were the sweep.
- **Source of the number:** the transcript `36797786-22b7-4368-a011-8c683a984c29.jsonl`, measured per `docs/cost-tracking.md`. Each message.id is counted once at its largest output, with no subagents.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none at verify. Five tests were added.
- **Follow-up work identified:** none new. The build's backlog-order note (FU-4, then FU-3, then FU-8) holds on my numbers.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — AC6 says "six SKIP lines", but the corpus helper adds six more on stderr. Counting by stream settled it.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — None. cargo-mutants is not installed here and it does not mutate `tests/support/` anyway, so hand mutants were the only option. A short note in the toolchain brief would save the next verify the check.

3. **If you did this task again, what would you do differently?**
   — Start the sweep first, as I did, but write the mutant script while it runs, so the gates follow straight after.
