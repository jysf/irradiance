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
  id: HANDOFF-244
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-04
  status: pending                  # pending | accepted | completed | rejected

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
  status: null                     # completed | blocked | rejected
  agent: null                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: null
  pr: null
  completed_at: null               # YYYY-MM-DD
  notes: null                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-244: Thread the developed mix and the mono develop, bit-identical for any thread count

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-121` to `claude-opus-5` (acting as
implementer) for the **build** cycle. Three additive public entries
(`develop_with_into_threaded`, `develop_with_scratch_into_threaded`,
`scratch_len_threaded`) run the develop, the mono develop and the developed mix alike,
over caller-passed scoped threads by bands of rows (`DEC-102`), every output byte equal to
`develop_with_into`'s at every thread count; the mix's threaded scratch is one band region
per band, checked exactly.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md` (onyx's
  DEC-129 reply: the three conditions)
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
  (its Design Notes are binding: output-identical is the gate; judge time on rounds)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-121-thread-the-developed-mix-and-the-mono-develop-bit-identical.md`
  (the prototype's numbers, the acceptance criteria, the failing tests, the rule-clause
  map, the mutants and the moved assertion are the contract)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The design probe** (outside the repo, notes folder
  `~/Library/Application Support/Claude/side-session-notes/local_583344fa-e7de-445f-8f7a-55ed5c422387/`):
  `spec-121-design-findings.md`; **`spec-121-design-failing-tests.diff.txt` (apply it
  first, `git apply`, against `main` `79477a6`; rustfmt-clean)**;
  `spec-121-design-red-on-main.txt`; `spec-121-design-prototype.diff.txt` (not lint-clean,
  `PROTOTYPE` comments; the shape, not the final code); `spec-121-design-thread-sweep.rs.txt`
  (copy it to `examples/` in a scratch worktree, never commit it);
  `spec-121-design-rounds-output.txt`; `spec-121-design-mutants.txt`.

### Decisions that apply

- `DEC-102` (proposed by this design): the six rules. Accepted at ship, with amendment
  lines in `DEC-060` §2 and `DEC-095` item 3.
- `DEC-101` and its acceptance section: the mono develop's passes, the normalise before
  any warp band, crop-column bands under 5 to 8.
- `DEC-095` items 2 to 4: the framed warp, the mix's one strip (now `B` bands), the CA
  column table.
- `DEC-093` item 3: `run_bands`, `carve_ring_segments` (the transposed segment carve).
- `DEC-092`, `DEC-044`: bit-identity by construction; the band halo.
- `DEC-060` §1 and §2: exact scratch; no allocation in the single-thread scratch form.
- `DEC-091` items 7 to 9: rounds. `DEC-009`: the panic-free lints.

### Constraints that apply

- `no-panics-on-untrusted-input`: every band slice, region and index stays total for any
  geometry and thread count (one-pixel crops, more threads than rows, `usize::MAX`
  threads). `get`, never indexing.
- `oracle-must-be-shown-red`: each pre-registered mutant red, with the failing test named,
  in a scratch copy, never left in `src/`.
- `test-before-implementation`: apply the failing tests first and watch them fail.
- `no-new-top-level-deps-without-decision`, `#![forbid(unsafe_code)]`: none.

### Prior related work

- SPEC-120 (PRs 455 to 459): the mono develop's framed warp and in-place normalise this
  tiles; its verify's F-4 and F-5.
- SPEC-108 / SPEC-109 (PRs 390 to 400): the threaded colour develop, `run_bands`, the
  segment carve, how its ceilings were judged.
- SPEC-051 (`DEC-044`): `run_row_bands`, the scoped-thread entries.
- SPEC-113: `perf-bench --rounds --against`.

### The design's probe, in brief

Mac16,8, M4 Pro, 14 cores, release, scratch worktrees of `main` `79477a6`.

- The failing tests pass on the prototype (13); `main`'s suite on it: 1,189 passed, 2
  failed (the two source-text tests listed as moves). Red on `main`: the two new binaries
  do not compile; `entries_for_cfa_and_mono` fails.
- Seven mutants red (1, 2, 5, 6, 7, 8, 10), each on the tests the spec names.
- Corpus sweep: 672 lines over 17 DNGs (568 develops, 104 refusals), each at threads 2, 8 and 64 through both threaded entries (4,032 threaded calls against `develop_with_into`): zero mismatches, 12 min 50 s (`spec-121-design-thread-sweep-output.txt`).
- Five rounds, T = 8, threaded over single-thread in one binary: mix 0.129 to 0.136 (Q3
  2,286 to 303 ms); mono develop 0.170 to 0.177 on the warped Leicas (Q3 404 to 69 ms; the
  single-threaded fix is about 20 ms of it), 0.131 on the M11 and Pixel 7 Pro. Peaks:
  `develop_threaded` +0.5 MB, `developed_mix_threaded` 1.010x to 1.014x.
- **The prototype's single-thread rows against `main`: M11 `develop` 1.155 (disjoint)**,
  the mix rows 1.007 to 1.035, the warped `develop` rows 0.986 to 1.028. Its per-pixel
  band offset (a `checked_sub` in the unwarped gather; the mix sink's `first`) costs the
  one-band path; keep the single-thread hot loops as `main` has them.

### Watch-outs

- **The fix is order-dependent.** A bad pixel's median includes neighbours the raster
  walk already fixed; do not band `copy_and_fix_bad_pixels` (mutant 5 shows why).
- **Two scopes, not one.** The normalise's bands must be joined before the warp's start;
  the warp's taps reach any `ActiveArea` row.
- **Orientation maps.** Output row `oy` is crop row `oy` (1, 2), `ch − 1 − oy` (3, 4),
  crop column `oy` (5, 6), `cw − 1 − oy` (7, 8) (`output_coords_from_crop`,
  `src/develop.rs` near `:656`). At one thread every range is the whole crop, so only
  threads ≥ 2 can show a wrong map; the failing tests run 2, 3, 4, 7, 8 and 64.
- **`perf-bench --against` and the new rows.** `main`'s binary has no `develop_threaded`
  or `developed_mix_threaded`; with `--entry develop` those rows print "no children" and
  the run exits 1 for that alone. Judge the threaded rows within the branch's binary
  (`--rounds 5` without `--against`), the single-thread rows against `main`.
- **The alloc binary counts every thread** and serialises its tests with a lock; add it to
  `app.just:60`'s debug re-run with the other `*_alloc` binaries.

## Expected Deliverables

- Code changes implementing SPEC-121's acceptance criteria; the failing-tests diff applied
  and passing; the moved assertion; the rustdoc and module doc; the `CHANGELOG` "Added"
  entry; the two `perf-bench` rows.
- `reports/perf/spec-121.toml` (the full sweep at the defaults) and the rounds output in the
  handback.
- A PR against `main` from `feat/spec-121-threaded-develop`, its description per
  AGENTS.md §13: this handoff, SPEC-121, STAGE-041, PROJ-006, `DEC-102`, `DEC-101`,
  `DEC-095`, `DEC-093`, `DEC-060`; any new `DEC-*`; provenance "none — no new algorithm";
  oracle: the single-thread develop as the oracle, the red-proof mutants.

## Out of Scope

- Threading the bad-pixel fix; any single-thread entry's behaviour, scratch or allocations.
- A threaded colour develop with options, a threaded `develop_into`, the threaded
  sensor-geometry entries.
- The harness's [XS] edges (an exact-match `--entry` included).
- Any output change or version bump; a dependency; `unsafe`.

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

- **Branch / PR:** [link]
- **Completed at:** YYYY-MM-DD
- **All acceptance criteria met?** yes/no (if no, explain)
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** <real number, or null + why>
- **Estimated USD:** <number, or null>
- **Duration (minutes):** <estimate>
- **Source of the number:** `/cost` | API `usage` | harness report | none available

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - [list]
- **Follow-up work identified:**
  - [any new specs that should be added to the stage's backlog]

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>
