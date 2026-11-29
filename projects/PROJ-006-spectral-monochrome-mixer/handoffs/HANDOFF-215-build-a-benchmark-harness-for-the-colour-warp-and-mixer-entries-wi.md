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
  id: HANDOFF-215
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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
  status: completed                     # completed | blocked | rejected
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 10619029               # REAL combined count — what cost-audit reads
  estimated_usd: 8.51              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 70
  branch: feat/spec-107-perf-bench
  pr: 387
  completed_at: 2026-11-28               # YYYY-MM-DD
  notes: "Build of the perf-bench harness and the STAGE-041 baseline. Sweep 722 s on an M4 Pro. Every pinned digest holds; AC4 is off by 0.39 percent; AC5 is inside the band. Tokens are a FLOOR taken before the handback commit."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-11-28
---

# HANDOFF-215: A benchmark harness for the colour, warp and mixer entries with a recorded baseline

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-107` to `claude-opus-5` (acting as
implementer) for the **build** cycle: `examples/perf-bench.rs`, its tested support module,
the `just perf-bench` recipe, and the first baseline run committed with the STAGE-041
summary.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
  (its Design Notes are binding)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-107-a-benchmark-harness-for-the-colour-warp-and-mixer-entries-wi.md`
  (the "How it works" list, the flag table, the entry table and the failing tests are the
  contract)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The shape to copy:** `examples/unpack-timing.rs` and its recipe at `app.just:458`.

### Decisions that apply

- `DEC-091` (new, proposed) — the measurement contract: a child per (body, entry), best of 5
  after 1 warm-up, T = 8, the OS peak from `/usr/bin/time`, attribution against a load
  child, the digest gate, and the TOML baseline. Accepted at ship.
- `DEC-010` — dev-only dependencies; `toml` is already one, so no new dependency.
- `DEC-016` — caller-owned buffers. The harness allocates dst and scratch outside the timed
  loop, as a caller would.
- `DEC-088` item 2 — with a mandatory warp the threaded colour forms fall back to the
  single-thread body; expect equal times on the Q2, Q3 and SL3.

### Constraints that apply

- `no-new-top-level-deps-without-decision` — none is added. No `libc`, no criterion.
- `no-copyleft-dependencies` — unchanged graph.
- `library-not-application` — nothing under `src/` changes; the harness is an example.
- `#![forbid(unsafe_code)]` (AGENTS.md §5) holds in spirit for the example too: no `unsafe`,
  no FFI.

### Prior related work

- SPEC-069 / `examples/unpack-timing.rs` — the timing-example shape and its machine lines.
- SPEC-100 (PR 377, 381) — the warped colour develop and its FU-3 and FU-4; the pins in
  `tests/leica_colour.rs:672-705`.
- SPEC-099 — the CA step and FU-8.

### Facts the design probe measured (2026-11-28, release, this machine)

Apple M4 Pro, 14 cores, 48 GiB, macOS 26.6.2. A throwaway example, one run per entry under
`/usr/bin/time -l`. Its source is outside the repo, at
`~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/spec-107-design-probe.rs.txt`.

- Q3, load (read + parse + unpack): 213,057,536 B max RSS. The file is 90,079,744 B and
  `src` is 121 MB.
- Q3 `develop_color_into`: 4.59 s, 1,060,208,640 B RSS, footprint 1,059,800,120 B, digest
  `3a822d1812f19464`.
- Q3 threaded at 8: 4.51 s, the same peak and digest.
- Q3 `srgb_linear_plane_into`: 2.63 s, 698 MB, `c6f67381a8b94593`.
- Q3 `mono_mix_plane_into` (LUMA): 2.45 s, 456 MB, `97329ab81317c5ec`.
- Q3 developed mix: 3.40 s, 576 MB, `e92825ab103f946b`.
- Q2 colour: 3.56 s, 844 MB, `15fde0a3aad3b45e`. Q2 mix: 2.73 s, 467 MB, `0ade89425f876db3`.
- SL3 colour: 4.78 s, 1,048 MB, `1d8d6442e403cd46`. SL3 mix: 3.49 s, 564 MB,
  `bf5fe5e4fe7a7c6c`.
- M11 colour: 1.38 s, 708 MB, `fb382cb038df474b`. M11 mix: 1.21 s, 356 MB.
- Pixel 7 Pro colour: 0.44 s, 128 MB, `21dfc243670b020e`.
- Q2 Monochrom `develop_into`: 0.78 s, 466 MB, `70ee1ab38fe6582a`. Its
  `develop_color_into` returns `NotAColorFilterArray`, and its developed mix errors too, so
  the colour entries are `n/a` on it.
- `develop_into` also runs on every CFA body (it develops the mosaic as mono). For example,
  Q2 0.79 s, `1c1ca269399d11ad`. So `develop` is measured on all six.
- The FNV digest matched every pinned value it was compared with: colour u16 and the
  default mix on the Q2, Q3 and SL3.
- The `/usr/bin/time -l` stderr block has the lines `   <n>  maximum resident set size` and
  `   <n>  peak memory footprint`; use the probe's Q3 colour text as the BSD fixture.

### Watch-outs found at design

- The child's stdout must carry only its one result line; anything else breaks the parse.
- `vec![0; n]` is lazily mapped. Do not pre-touch the buffers.
- Run children one after another, never in parallel.
- A full sweep at the defaults takes about 12 minutes; run it in the background.
- The `-PB` bodies have no licence. Commit only the TOML of scalars and digests, never a
  file, a crop or an image.
- `reports/` holds only `daily/` and `weekly/` today; `reports/perf/` is new.
- Commit-message bodies must be plain prose with no code tokens. The push ruleset rejects
  backticks, arrows and flags.

## Expected Deliverables

- `examples/perf-bench.rs`, `tests/support/perf_bench.rs`, `tests/perf_bench.rs` (the 12
  failing tests in the spec, passing).
- `app.just` recipe `perf-bench *ARGS`, and one line in AGENTS.md §6.
- `reports/perf/stage-041-baseline.toml` from a full default run on a clean commit of the
  build branch, and a `## Baseline` section in the STAGE-041 file.
- In the handback: the AC3 red-proof output (the mutated copy exits 1, the control exits
  0), the AC4 attribution arithmetic for the Q3 colour row, the AC5 band check, the AC6
  empty-corpus run, and the total wall time of the sweep.
- `just test`, `just lint-ci`, `just fmt-check`, `just doc-check` and `just validate`
  green. A PR against `main` from `feat/spec-107-perf-bench`, referencing HANDOFF-215,
  SPEC-107, STAGE-041, PROJ-006 and DEC-091.

## Out of Scope

- Any change under `src/` or to `Cargo.toml`; any optimisation (the later STAGE-041 specs).
- A CI job that runs the harness, or any time or memory gate.
- Allocation counting, `unsafe`, FFI, new dependencies.
- Bodies beyond the six.
- Reordering the STAGE-041 backlog from the baseline. Report what the baseline suggests in
  the handback; the orchestrator decides.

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

- **Branch / PR:** `feat/spec-107-perf-bench`, PR 387 (https://github.com/jysf/irradiance/pull/387).
- **Completed at:** 2026-11-28.
- **All acceptance criteria met?** Yes. Each one was checked against the committed baseline or a local run:
  - **AC1:** 66 rows: 57 measured (5 colour bodies × 11, plus `unpack` and `develop` on the Monochrom) and 9 `n/a`. No row errored, and the sweep exited 0.
  - **AC2:** all 9 pins hold: `colour_u16`, `colour_f32` and `developed_mix` (`mix[0]`) on the Q2, Q3 and SL3 equal `DEVELOPED_PINS`. Every threaded form equals its single-thread form, and every `developed_mix_scratch` equals `developed_mix`, on all five colour bodies.
  - **AC3 red-proof:** in a copy of the baseline outside the repo, only the Q2 `colour_u16` digest was changed (`...b45e` to `...b45f`). Running `just perf-bench --body Q2 --entry colour_u16 --baseline <copy>` exits 1 and prints exactly `perf-bench: DIGEST MISMATCH LEICA-Q2/L1000750.DNG colour_u16 expected 15fde0a3aad3b45f got 15fde0a3aad3b45e`. The unmutated copy exits 0 with no mismatch, and its ratio column reads `time 0.93x peak 1.00x`, so time never gates.
  - **The two other gates, red-proofed by temporary uncommitted patches to the example:**
    - **Warm-up:** the last timed run's digest was XORed with 1. On the Pixel, `--entry develop` exits 1, with `DIGEST MISMATCH ... develop expected 54bfbe883757345e got 54bfbe883757345f (timed run 5 against the warm-up)` and the same line for both mixes.
    - **Threaded:** one output sample of `colour_u16_threaded` was flipped. On the Pixel it exits 1, with `DIGEST MISMATCH ... colour_u16_threaded expected 21dfc243670b020e got 82229c32890061af`.
    - Both patches were reverted with a checkout.
  - **AC4:** every measured row has `peak_rss_bytes`, `peak_footprint_bytes` and `load_peak_rss_bytes`. For the Q3 `colour_u16` row:
    - peak 1,061,961,728 minus load 214,171,648 gives delta 847,790,080 B;
    - delta minus dst 361,912,320 gives 485,877,760 B;
    - the pre-registered 484 MB is 3A + A at A = 60,496,384 samples × 2 B, which is 483,971,072 B;
    - the error is +0.39 %, well inside 5 %. Footprint tracks RSS within about 1 MB on every row.
  - **AC5:** the Q3 `colour_u16` best is 4.309 s (band 3.5 to 5.5 s) and its peak is 1.062 GB (band 0.95 to 1.15 GB). Both are inside the band. `[settings]` records runs 5, warm_up 1, threads 8 and available_parallelism 14.
  - **AC6:** with `IRRADIANCE_CORPUS_DIR` set to an empty directory, the run prints six `SKIP` lines and exits 0.
  - **AC7:** `--runs 0`, `--threads 0`, `--runs x` and `--frobnicate` each exit 2 with the reason and the usage line. `--help` exits 0.
  - **AC8:** the TOML parses with `toml` (the round-trip test) and with Python's `tomllib`. It has `[machine]`, `[settings]` and 66 `[[result]]` rows, and every key is a listed scalar or a digest.
  - **AC9:** the baseline came from commit `854bae6`, clean (`built_from = "v0.2.7-40-g854bae6"`). STAGE-041 has its `## Baseline` section.
  - **AC10:** `git diff origin/main -- src/ Cargo.toml` is empty. The gates passed: `just test` (1,071 passed, 0 failed, with the corpus), `just lint`, `just lint-ci`, `just fmt-check`, `just doc-check`, `just validate`, `just cost-audit` and `just semver-check`.
- **Failing tests first:** the spec's twelve tests were written alongside the module rather than against a stub, so there was no recorded stub-red run. Instead, each distinguishing fixture was proven by mutation, and each of these six turned exactly one test red:
  - dropping the GNU × 1024;
  - taking the median at index (len − 1) / 2;
  - hashing the `u16` digest big-endian;
  - hashing the `f32` by value (`abs`);
  - writing `None` as 0;
  - switching the baseline digest gate off.
- **Sweep wall time:** 722 s (12.0 min), 22:22 to 22:34 EST. `mediaanalysisd` held about one core throughout; nothing else was building. A wait of up to 20 minutes for another session's builds to finish ran first. The 1-minute load average was 13 at the start and 3 at the end. All of this is noted at the top of the baseline file.

### Baseline headlines (best of 5, peak RSS)

- **Q3:**
  - `colour_u16` 4,309 ms and 1,062 MB.
  - `colour_f32` 4,405 ms and 1,424 MB.
  - The threaded forms take 4,273 and 4,275 ms (they fall back) at the same peaks.
  - `srgb_plane_u16` 2,352 ms and 700 MB; `srgb_plane_f32` 2,252 ms and 1,063 MB.
  - `mix_plane` 2,403 ms and 458 MB.
  - `developed_mix` 3,418 ms and 577 MB; the scratch mix 3,409 ms and 577 MB.
  - `develop` 944 ms and 577 MB; `unpack` 285 ms; load 214 MB.
- **Three largest best times per body:**
  - **Q2:** u16 threaded 3,522, `colour_u16` 3,478 and `colour_f32` 3,423 ms. The f32 forms have the largest peak, 1,126 MB.
  - **Q3:** `colour_f32` 4,405, `colour_u16` 4,309 and f32 threaded 4,275 ms. The f32 forms peak at 1,424 MB.
  - **SL3:** `colour_f32` 4,404, f32 threaded 4,384 and u16 threaded 4,308 ms. The f32 forms peak at 1,412 MB.
  - **M11:** `developed_mix_scratch` 1,090, `developed_mix` 1,088 and `colour_f32` 1,028 ms. The f32 threaded form peaks at 1,073 MB.
  - **Pixel 7 Pro:** the scratch mix 557, `developed_mix` 556 and `colour_f32` 382 ms. The `srgb_plane_f32` form peaks at 197 MB.
  - **Q2 Monochrom:** `develop` 694 and `unpack` 9 ms, with a peak of 467 MB.

### What the baseline suggests for the backlog order (the orchestrator decides)

1. **FU-4, threading the warped gather, first.** On the unwarped M11 and Pixel, threading cuts the colour develop 7.2× and 6.9×. On the warped Q2, Q3 and SL3 it buys nothing (fallback). At the M11's ratio, the Q3 `colour_u16` would drop from 4.3 s to about 0.6 s.
2. **FU-3, the camera ring, second.** The Q3 colour delta less dst is 486 MB, which is the camera buffer plus the green plane (484 MB). The ring removes up to about 360 MB, and about 480 MB if the green plane also goes. That is a third to nearly half of the 1.06 GB peak. The f32 forms (1.42 GB) gain the same absolute amount.
3. **FU-8, the CA step, third.** `srgb_plane_*` and `mix_plane` take 2.3 to 2.5 s on the Q3 and SL3, against 0.92 to 1.0 s on the M11, which has about the same pixel count and no warp. So FU-8 can win at most about 1.4 s per call. The stage's estimate of 0.3 to 0.5 s fits inside that.
4. The mixes (`developed_mix` at 3.4 s on the Q3, against `develop` at 0.94 s) are the largest cost the backlog does not name. They spend about 2.5 s in the warped path. A line for a faster developed mix may be worth adding once FU-4 shows how much of that is the gather.

### Cost self-report

- **Tokens (total):** 10619029. This is a floor, measured just before the handback commit.
- **Estimated USD:** 8.51.
- **Duration (minutes):** about 70, of which about 20 were spent waiting for a quiet machine and 12 on the sweep.
- **Source of the number:** the transcript `c15d5e8b-bb55-48d7-acce-c383cc50ab7a.jsonl`, measured per `docs/cost-tracking.md`. Each `message.id` is counted once at its largest output, with no subagents. Opus rates are 5 and 25 USD per million, cache reads 0.1×, and 1-hour cache writes 2×.

### Drift and new artifacts

- **New decisions emitted:** none. DEC-091 stays `proposed` until ship.
- **Deviations from spec:**
  - **The scratch-mix pair is also gated.** `developed_mix_scratch` against `developed_mix` is checked beside the threaded pairs. DEC-091 item 5 names only threaded against single, but AC2 requires the equality, so the harness enforces it too.
  - **Two extra tier-A tests (14 in all, not 12):** `threaded_or_scratch_partner_mismatch_is_named` and `a_timed_run_that_differs_from_the_warm_up_is_found`.
  - **`[settings]` gains `time_tool`** (`/usr/bin/time -l`), and `[machine]` keys are written sorted, because that is the order the `toml` reader returns. `[machine]` also has `logical_cores` and `memory_bytes`, as item 6 asks.
  - **The baseline file starts with a comment block** (the commit, command, date, wall time and machine state). It was added after the run by hand, because the flag table has no `--note`. The data lines are the harness's output, unchanged.
  - **The `load` child prints a child line too** (its one unpack time and the plane digest). The parent uses only its peak.
  - **The `unpack` row's dst is the `src` plane,** which the load child also holds. So its delta is about 0, and delta − dst is negative by construction. The table prints the signed delta.
  - **Per-row progress lines go to stderr** while the sweep runs. Stdout has only the table, the machine lines and the results path.
- **Follow-up work identified:**
  - A possible STAGE-041 line for the developed mix's warped path (see the order note above).
  - On Linux, the memory columns need GNU `time` (as the maintainer settled). A busybox `time` prints no RSS line, so the columns read `n/a` there.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Very little. The one gap is that "note in the baseline what else was running" has no field or flag in the contract, so it went into a comment block.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — "Run on a quiet machine" needs a rule for what counts as quiet when other sessions share the host. I waited up to 20 minutes and then recorded the state. DEC-091's revisit clause (more than 10 % run-to-run) covers the risk afterwards.

3. **If you did this task again, what would you do differently?**
   — Commit a stub module and run the tests red before writing the real one, as the order of work asks, instead of proving the fixtures by mutation afterwards.
