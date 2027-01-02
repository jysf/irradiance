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
  id: HANDOFF-275
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-31
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-131

project:
  id: PROJ-002
  stage: STAGE-048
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

# HANDOFF-275: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5` (acting as `architect`) hands `SPEC-131` to `claude-opus-5` (acting as `implementer`, a separate Claude Code session in
its own worktree) for the **build** cycle. The task is one new test file, `tests/image_quality.rs`, which measures developed synthetic pictures against
their known true values. No library code changes.

**Start only when** the design PR (SPEC-131, STAGE-048, this file) is merged to `main`.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-002-bayer-colour-develop/brief.md`
- **Stage:** `./projects/PROJ-002-bayer-colour-develop/stages/STAGE-048-image-quality-tests-for-the-developed-picture.md`
- **Spec:** `./projects/PROJ-002-bayer-colour-develop/specs/SPEC-131-image-quality-tests-sharpness-demosaic-detail-and-noise.md`. The contract is its pictures, figures, tables, AC1 to AC8 and the failing tests.
- **Build prompt:** `./projects/PROJ-002-bayer-colour-develop/specs/prompts/SPEC-131-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-031`: the demosaic, and what it says about the strength of its colour correction.
- `DEC-106` and `DEC-024`: the two warp kernels. `DEC-106` has the cubic weights.
- `DEC-052`: `Sensor` and `Cfa` are `#[non_exhaustive]`, so start from their `test_fixture()`.
- `DEC-084`: the developed mix.

### Constraints that apply

- `oracle-must-be-shown-red`, `test-before-implementation`: see AC5, AC6 and the spec's red-first rule.
- `no-new-top-level-deps-without-decision`: no dependency, in the library or for tests.
- `one-spec-per-pr`.

### Prior related work

- `docs/reviews/2026-12-30-ir-review-01/probe/src/bin/qualitydesign.rs` and `probe/results/qualitydesign.txt`: the design's own measurements. Our own
  code, so it may be read. It is dense; write the test plainly rather than pasting it.
- `tests/warp_kernel.rs` (`SPEC-129`): the same pattern of a rewrite inside the test with faults put into it.

## Expected Deliverables

- `tests/image_quality.rs` with the eight tests the spec names, all passing.
- A PR against `main` from `test/spec-131-image-quality`. Its description lists this handoff, the spec, stage and project, "new DEC: none", and the AC6 table.
- **The AC6 table:** for each of the ten faults put into a scratch copy of the library, which tests went red, and the unchanged copy's result.
- The debug-build running time of the file.
- The gates, run and named in the handback: `just test` (it already passes the all-features flag); `just lint`, `just lint-ci`, `just lint-no-allow`, `just fmt-check`;
  `just doc-check`; `just msrv`; `just validate`; `just cost-audit`; `just decisions-index --check`.

## Out of Scope

- Any edit under `src/`, including a fix to the demosaic.
- Coloured pictures, real photographs and comparisons with other engines.
- Editing or removing an existing test.

## Watch-outs (read before the first edit)

- **Two-sided.** A figure that improves must fail too. Do not write the limits as ceilings.
- **Values come from the spec.** If a figure lands outside its band, here or on the x86_64 CI leg, stop and report it. Do not re-record it or widen the band.
- **The colour warp must be mandatory** (`flags = 0`). An optional one is skipped, and the test then measures no warp at all.
- **Zero the black levels together:** `black_level`, `black_levels` with four entries, and `black_levels_exact`. A single entry is refused.
- **All four Bayer phases.** The design's rewrite handles RGGB only, which is all AC5 needs. AC2 needs the library on all four.
- **Faults go into a scratch copy**, never this worktree. Each replacement must be checked to have matched the source, or the fault was not planted.
- **G1 and G2** change the choice of axis in the green step only. D1 changes the diagonal step only.
- **Shared fixtures.** `tests/support/developed_mix.rs` needs its sibling modules declared in the crate root; see how `tests/developed_mix.rs` does it.
- Do not open the source of any RAW engine.
- Commit bodies are plain prose with no code tokens, or the push is rejected. Use `/usr/bin/git` and stage explicit paths.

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
