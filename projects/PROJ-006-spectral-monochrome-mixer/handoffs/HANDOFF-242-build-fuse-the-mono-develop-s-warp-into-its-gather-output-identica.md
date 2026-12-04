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
  status: pending                  # pending | accepted | completed | rejected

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

# HANDOFF-242: Fuse the mono develop's warp into its gather, output-identical

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-120` to `claude-opus-5` (acting as
implementer) for the **build** cycle. The mono develop with a warp writes the warp straight
into `dst` through the crop and orientation map (`DEC-095`'s framed warp, given a row
stride), and with `FixBadPixelsConstant` normalises the fixed plane copy in place and warps
from it at stride `W` (`DEC-101`). No second `ActiveArea` buffer, no gather; every output
byte unchanged; `scratch_len` `P` with the fix and `A` with a warp alone, still exact.

**Before you start:** the PR body of the design asks the maintainer to confirm `DEC-101`
item 4 (keep the exact-length scratch, recommended, or accept "at least `scratch_len`").
Build what the merged design says. If the merged spec still says exact, AC4 is as written.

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
  contract recommendation. Accepted at ship, with amendment lines in `DEC-060` §3 and §4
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
