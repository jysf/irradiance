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
  id: HANDOFF-264
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-28
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-101

project:
  id: PROJ-008
  stage: STAGE-039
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

# HANDOFF-264: Verify SPEC-101, extended Reinhard tone map on scene-linear f32

## Delegation Summary

The PROJ-008 orchestrating session (acting as `architect`) hands `SPEC-101` to a cold
`claude-opus-5` session (acting as `verifier`) for the **verify** cycle of the build merged
in PR 524 (`feat/spec-101-extended-reinhard-tone-map`, merge commit `88a97e2` on `main`;
build handback in HANDOFF-263). The verify is independent and non-negotiable (`DEC-003`).
Re-derive every check from the spec, `DEC-089` and the code on `main`; do not take the
builder's report as evidence.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-101-extended-reinhard-tone-map-on-scene-linear-f32.md`
  (rule 1 and rule 2, AC1 to AC12, the rule-clause map, mutants M1 to M13)
- **Decision:** `./decisions/DEC-089-the-scene-linear-tone-map-is-extended-reinhard-per-channel-in-basic-operations-f64-and-refuses-non-finite-input.md`
- **Build handback:** `HANDOFF-263` (read it last, after forming your own view).
- **Verify prompt:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/prompts/SPEC-101-verify.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`; `AGENTS.md` section 15 "During verify".

### Decisions that apply

`DEC-089`, `DEC-009` (negative control), `DEC-021` (the in-process oracle red-proof shape),
`DEC-051` (wildcard-free `kind`), `DEC-058` (non-exhaustive options with a documented
`Default`), `DEC-025`, `DEC-016`, `DEC-079`.

### Constraints that apply

`oracle-must-be-shown-red`, `test-before-implementation`, `no-panics-on-untrusted-input`,
`provenance-recorded-per-algorithm`, `no-new-top-level-deps-without-decision`,
`one-spec-per-pr`, `library-not-application`.

## Expected Deliverables

A verdict on the SPEC-101 build with findings labelled `SB-N` (ship-blocking) or `FU-N`
(follow-up), numbered from 1, written into this handoff's `## Handback`; the handback block
filled with a real `tokens_total`; `just handback-sync SPEC-101`; a verify PR against `main`
from branch `verify/spec-101-extended-reinhard-tone-map` holding only this handoff, the spec's
verify cost and verdict fields, and the timeline. No change to the build's code or tests.

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold. Attack, at least:

1. **The oracle.** Run `tests/tone_map_oracle.rs` and watch its red-proof. Then check it
   independently: is the oracle's form really written from Eq. 4 and not copied from
   `src/tone.rs`? Apply each designed fault M1 to M7 to a **scratch copy** of the crate
   (never the worktree) and confirm the oracle or the named test goes red; confirm the
   2-ulp move gives exactly 1 disagreement and the true output gives 0.
2. **The refusal order and dst-untouched rule** (rule 1, AC5): mutants M8 (last bad index),
   M9 (write as you go), M10 (exclusive range ends), an always-validate `None`, and a swap
   of any two checks. Each must go red in `tests/tone_map.rs`.
3. **The no-FMA claim** (rule 3): confirm no `mul_add` or transcendental on the path, that
   the source scan truly reads code (plant a `.mul_add(` in a scratch copy and see the scan
   fail), and that the pinned expression has no `a*b + c` pair a compiler could fuse.
4. **The determinism hashes** (AC8): confirm the constants were recorded once and that the
   x86_64 CI leg passed on `88a97e2` (`gh run list --branch main`); run the red-proof;
   apply the `f32`-arithmetic mutant M11 and the state-carrying mutant M12 to a scratch copy
   and see the hash and the slice test move. Confirm no existing hash constant changed.
5. AC9 (nothing else moves), AC11 (rustdoc states the contract; read it, not only the
   test), AC12, the provenance row's class and the CHANGELOG entry.
6. The builder's three deviations: `tests/support/tone_map_sweep.rs`, the extra oracle
   negatives, and M4/M5 checked at exposure 2, white point 4.

Mutants are crash-safe: copy the crate to a scratch directory, mutate there, run there,
delete it. Never leave a mutant in the worktree; `git status` must be clean of `src/` and
`tests/` changes at the end.

Output exactly ONE of: APPROVED (at commit SHA) / PUNCH LIST / REJECTED.

## Out of Scope

Fixing anything found (a finding, not a fix); merging, tagging, publishing; touching
PROJ-007 files or PR 507; the encoder and Hable specs.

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
