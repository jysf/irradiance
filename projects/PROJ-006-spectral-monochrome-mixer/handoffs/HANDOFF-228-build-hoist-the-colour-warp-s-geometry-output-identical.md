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
  id: HANDOFF-228
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-01
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-114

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

# HANDOFF-228: Hoist the colour warp's geometry, output-identical

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-114` to `claude-opus-5` (acting as
implementer) for the **build** cycle. The warped colour develop builds `DEC-095` item 1's
`RadialMap` once per call over the `ActiveArea` and samples its three camera planes through
it, instead of calling `source_coord` (a tangential check, the plane constants and a
`hypot`) at every output pixel. Every output byte unchanged (the `DEC-095` item 1
amendment). Build it after SPEC-113 ships, and judge the time ceilings with its rounds.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
  (its Design Notes are binding: output-identical is the gate)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-114-hoist-the-colour-warp-s-geometry-output-identical.md`
  (the measured variants, the acceptance criteria, the failing tests, the rule-clause map
  and the mutants are the contract)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The design probe** (outside the repo, notes folder
  `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/`):
  `spec-114-design-findings.md`; `spec-114-design-prototype.diff.txt` (against `main`
  `bf1a8c1`, switched by `IRR_HOIST` 1 to 4; not lint-clean); `spec-114-design-sweep.rs.txt`
  (the corpus sweep, an example file); `spec-114-design-rounds.sh.txt` and
  `spec-114-design-rounds-output.txt`.

### Decisions that apply

- `DEC-095` item 1 and its amendment (proposed by this design, accepted at ship): the
  hoisted map, now for the colour warp too.
- `DEC-088` item 2 — the warped colour develop's arithmetic (one source per pixel, the
  kernel per plane).
- `DEC-093` — the ring gather and `read_row_bounds` (unchanged).
- `DEC-091` and its items 7 to 9 (SPEC-113) — how AC6 and AC7 are measured.
- `DEC-009` — the panic-free lints.

### Constraints that apply

- `no-panics-on-untrusted-input` — the map and the sample stay total for any geometry
  (`m = 0`, an empty `ActiveArea`, extreme coefficients that make sources NaN or infinite).
- `oracle-must-be-shown-red` — each pre-registered mutant red, with the failing test named.
- `#![forbid(unsafe_code)]`, no new dependency.

### Prior related work

- SPEC-112 (PRs 411 to 415) — `RadialMap`, `radial_plan` and their tests, including the
  extreme-magnitude test its verify added.
- SPEC-108 and SPEC-109 — the threaded warped colour develop and its ring gather, and the
  `MAIN_RING_PINS` that pin it at every orientation and thread count.
- SPEC-113 — the rounds mode for AC7.

### Facts the design probe measured (2026-12-01, this machine)

Mac16,8, M4 Pro, release, scratch worktrees of `main` `bf1a8c1`, load 4.1 to 6.2 (other
sessions' tests were running).

- **Variants on the Q3** (one child per row): `main` `colour_u16` 4,023 / 4,104 ms; variant 1
  (the map once per call, `row(y)` per pixel) 3,262 to 3,320; variants 2 (taps once) and 3
  (plus `row` per output row) 3,402 to 3,450; variant 4 (1 plus the CA column table) 3,263
  to 3,279. Threaded 559 against 470 to 485. All four variants alike: the gain is the
  plane constants and the `hypot`.
- **Five alternating rounds, variant 1 over `main`** (median of the per-child best of 5):
  `colour_u16` / `colour_f32` Q3 0.818 / 0.825, Q2 0.814 / 0.823, SL3 0.822 / 0.831;
  threaded Q3 0.839 / 0.841, Q2 0.834 / 0.838, SL3 0.831 / 0.831; every Leica range
  disjoint from `main`'s. Pixel 7 Pro 0.956 to 1.002 and M11 0.998 / 1.003, ranges
  overlapping (no colour warp runs there). Load 3.2 to 5.9, one spike to 11.9.
- **Corpus sweep, main against variant 1:** 16 DNGs, 256 lines a side, identical (160
  digests, 96 refusals).
- **Peaks:** unchanged to within 1 MB.

### Watch-outs found at design

- **Over the `ActiveArea`, not the plane or the crop.** `warp_sample3` is called with
  `aw, ah` and `ActiveArea` coordinates (crop origin plus crop position). The map must be
  built with the same, and `row` and `source` fed the same coordinates.
- **Before any band.** Build the map in `develop_color_warped` from `radial_plan`, so any
  error it could return comes before `dst` is touched (AC4). For an identity `W` the gather
  keeps copying.
- **No colour-local copy of the constants.** Reuse `RadialMap::new`, `row` and `source`,
  so SPEC-112's bit-for-bit tests cover the colour path's geometry too.
- **Orientations 5 to 8** walk a crop column per output row, so `y` changes every pixel;
  `row(y)` per pixel is what the prototype did and measured. If you cache it, AC3 at
  orientations 5 to 8 is the test that catches a stale row.
- **AC7 is judged on rounds, not one sweep.** One full `just perf-bench` still runs for AC5
  and AC6 and is committed as `reports/perf/spec-114.toml`.
- **Pins first, measure second.** Tier-B tests and the corpus sweep before the rounds.
- The design's rounds (16 rows plus the M11 control, five rounds, both binaries) took about
  34 minutes; the corpus sweep about 6 minutes a side.
- The `-PB` bodies have no licence. Commit only the TOML of scalars and digests.
- Commit-message bodies must be plain prose with no code tokens. The push ruleset rejects
  backticks, arrows and flags; reword rather than retry.

## Expected Deliverables

- The `src/color.rs` and `src/warp.rs` change implementing the `DEC-095` item 1 amendment,
  with the doc text the spec lists moved.
- The failing tests in the spec passing, and each pre-registered mutant shown red by a
  temporary patch (or shown equivalent, with why), the failing test named in the handback.
- `reports/perf/spec-114.toml`: the full `just perf-bench` sweep at the defaults from a
  clean commit of the build branch, exiting 0 against the committed baseline. AC6 from it.
- AC7's rounds: every row's median ratio and both ranges, the children, any slow child, the
  load.
- The corpus sweep's line count and result.
- One `CHANGELOG.md` `[Unreleased]` "Changed" entry.
- `just test` (with the corpus), `just lint-ci`, `just fmt-check`, `just doc-check`,
  `just lint-no-allow`, `just wasm-check`, `just validate`, `just cost-audit` and
  `just decisions-audit` green; the `demosaic` fuzz target for at least 10 minutes. A PR
  against `main` from `feat/spec-114-colour-warp-hoist`, referencing HANDOFF-228, SPEC-114,
  STAGE-041, PROJ-006 and DEC-095.

## Out of Scope

- Sharing the bilinear taps across the three planes, a per-row cache, the CA column table
  in the warped band (measured: no gain), unless AC1 to AC3 hold and AC7 shows a gain.
- `read_row_bounds`, the CA arithmetic, the ring, the band plan, the mono develop and the
  mix.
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
