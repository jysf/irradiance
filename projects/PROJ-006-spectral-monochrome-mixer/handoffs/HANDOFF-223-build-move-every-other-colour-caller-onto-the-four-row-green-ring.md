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
  id: HANDOFF-223
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-11-30
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-111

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

# HANDOFF-223: Move every other colour caller onto the four-row green ring

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-111` to `claude-opus-5` (acting as
implementer) for the **build** cycle. Every colour caller keeps its finalised green in
`DEC-093`'s four-row ring instead of a `w·h` plane or a band's green rows (`DEC-094`), every
output byte unchanged. The developed mix's `scratch_len` shrinks to `T + R` with
`T = w·(min(h, 4) + 8)`.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
  (its Design Notes are binding: output-identical is the gate)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-111-move-every-other-colour-caller-onto-the-four-row-green-ring.md`
  (the caller list, "Interaction with the CA step", "Time, probed", the acceptance criteria,
  the failing tests, the rule-clause map, the mutants and the moved assertions are the
  contract)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The design probe** (outside the repo, notes folder
  `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/`):
  `spec-111-design-findings.md`; `spec-111-design-prototype.diff.txt` (part 1, the plain
  ring the design chose; part 2, the hoisted form it measured and did not choose; both
  against `main` `5be4531`, not lint-clean); `spec-111-design-sweep.rs.txt` (the corpus
  sweep binary, an example file); `spec-111-design-rounds.sh.txt` (the alternating rounds);
  `spec-111-design-rounds-output.txt`.

### Decisions that apply

- `DEC-094` (proposed by this design) — the rule: the ring for every caller, `min(h, 4)`
  rows, the mix's new `T`, the plane as a test oracle. Accepted at ship, with amendment lines
  in `DEC-093`, `DEC-042`, `DEC-084` item 6 and `DEC-088` item 4.
- `DEC-093` — the ring and the `GreenRows` type parameter; why four rows.
- `DEC-042` — the fused kernel: green row `y + 1` is final before row `y` is emitted.
- `DEC-044` — bands and their invariance in `threads`; the `_rows_` forms tile.
- `DEC-060` §2 — `scratch_len` is exact; the scratch form allocates nothing.
- `DEC-087` item 4, `DEC-088` items 3 and 4 — the CA delay ring (untouched) and the mix's
  scratch formula (amended).
- `DEC-091` — the measurement; AC8 is against named baseline rows.
- `DEC-009` — the panic-free lints.

### Constraints that apply

- `no-panics-on-untrusted-input` — the ring's work sizes and slicing must stay total for
  any width and height (including `h < 4` and zero).
- `oracle-must-be-shown-red` — each of the five mutants red, with the failing test named.
- `no-new-top-level-deps-without-decision`, `#![forbid(unsafe_code)]` — none.

### Prior related work

- SPEC-109 (PRs 397 to 400) — the ring, `develop_rows_banded_ring_in`,
  `green_ring_traversal_equals_the_plane`, `tests/colour_ring_alloc.rs`.
- SPEC-110 (PRs 401 to 405) — the CA step's speed-up; its verify's lesson that one sweep
  cannot judge a thin ceiling.
- SPEC-093 and SPEC-100 — the developed mix's strips and scratch formula.
- SPEC-107 — `just perf-bench` and the baseline.

### Facts the design probe measured (2026-11-30, this machine)

Mac16,8, M4 Pro, release, scratch worktrees of `main` `5be4531`; load 2 to 6 from Safari,
WindowServer and other apps.

- **Plain ring, full `perf-bench`** (547 s): exit 0 against the baseline, every digest
  equal. Peaks: about −121 MB on every 60 MP `srgb_plane_*` and `mix_plane` row and the
  M11's four `colour_*` rows, −95 MB on the Q2, −23 MB on the Pixel, −10 MB on the M11
  `developed_mix` rows; the warped `colour_*` and the warped `developed_mix` rows unchanged.
- **Plain ring, five alternating rounds** (median of the per-child best of 5, branch over
  main): Q3 `srgb_plane_u16` 1.001, `srgb_plane_f32` 1.016, `mix_plane` 1.006,
  `developed_mix` 1.003, scratch form 1.004; M11 `colour_u16` 0.992, threaded 0.990,
  `mix_plane` 1.013, `developed_mix` 1.009 and 1.008; Pixel `mix_plane` 1.010, `colour_u16`
  1.013, threaded 1.002; Q2 `mix_plane` 1.007.
- **Hoisted form, three rounds:** Q3 0.986 to 0.995; M11 `colour_u16` 1.016, `mix_plane`
  1.028; Pixel 1.016 to 1.020. Not chosen.
- **Corpus sweep, main against the plain ring:** 16 DNGs under the corpus, 651 lines a side (619 output lines: 373 digests and 248 identical refusals, plus 32 `SCRATCHLEN` lines), 494 s each, run side by side. Every output line identical. The 18 `SCRATCHLEN` lines that differ are the 9 files without an applied warp, under both framings, each smaller (the M11 5,025,472 to 114,432 samples; the 5D Mark III 3,119,840 to 71,040).

### Watch-outs found at design

- **Change only where the storage is chosen.** Four places: `develop_color_fused` (and its
  `_in`), `develop_rows_banded`, `develop_rows_banded_in`, and the two callers that allocate
  the plane (`develop_color_with`, `srgb_linear_plane_shifted`). Plus `GreenRing::rows` and
  `mix_strip_work_len`. Leave the kernel's per-pixel green indexing alone unless AC9 holds
  on the same statistic.
- **`GreenRing::rows(h) = min(h, 4)`** matters only for planes under four rows, but it is
  what makes the mix's new `scratch_len` never larger than today's (AC6). The warped band's
  `band_ring_work_len(w) = 12·w` stays; the traversal slices `work.get_mut(..needed)`.
- **Keep the oracles.** Copy today's plane-indexed whole-plane and band traversals into
  `#[cfg(test)]` before switching, so AC1 and AC2 compare against today's code, not a
  rewrite.
- **`scratch_len` changes.** Move exactly the assertions the spec lists; every relational one
  should hold as written. If another numeric pin of the mix's scratch turns up, it is a
  missed move: list it in the handback.
- **AC9 is judged on alternating rounds, not one sweep.** At least five rounds, median of
  the per-child best, ceiling 1.04×. Use two scratch worktrees (main at the merge base, the
  build head), each with its own `target/`. Time only with none of your own jobs running,
  and record the load. One full `just perf-bench` sweep still runs for AC4 and AC8 and is
  committed as `reports/perf/spec-111.toml`.
- **Pins first, measure second.** Run the tier-B tests and the corpus sweep before the
  rounds.
- The full sweep takes about 9 minutes; five rounds of the 14 target rows about 45 minutes
  (both binaries); the corpus sweep about 8 minutes a side.
- The `-PB` bodies have no licence. Commit only the TOML of scalars and digests.
- Commit-message bodies must be plain prose with no code tokens. The push ruleset rejects
  backticks, arrows and flags; reword rather than retry.

## Expected Deliverables

- The `src/demosaic.rs`, `src/color.rs` and `src/develop.rs` change implementing `DEC-094`,
  with the doc text the spec lists moved.
- The failing tests in the spec passing, the moved assertions moved, and each of the five
  pre-registered mutants shown red by a temporary patch, with the failing test named in the
  handback.
- `reports/perf/spec-111.toml`: the full `just perf-bench` sweep at the defaults from a clean
  commit of the build branch, exiting 0 against the committed baseline. AC8's peaks from it.
- AC9's rounds: every row's median ratio and range, the round count, the load.
- The corpus sweep's line count and result, and the `SCRATCHLEN` lines that changed.
- One `CHANGELOG.md` `[Unreleased]` "Changed" entry (the spec gives its content).
- `just test` (with the corpus), `just lint-ci`, `just fmt-check`, `just doc-check`,
  `just lint-no-allow`, `just wasm-check`, `just validate` and `just cost-audit` green; the
  `demosaic` fuzz target for at least 10 minutes. A PR against `main` from
  `feat/spec-111-green-ring`, referencing HANDOFF-223, SPEC-111, STAGE-041, PROJ-006 and
  DEC-094.

## Out of Scope

- Dropping the developed mix's strips (`DEC-094` option D; the developed-mix-cost line).
- The warped colour develop, the CA step, `H`, `ca_ring_len`.
- Threaded sensor-geometry entries; the harness's slow-mode handling.
- Any output change, a public API change, a new dependency, `unsafe`, a CI time gate.
- Replacing `reports/perf/stage-041-baseline.toml`.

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
