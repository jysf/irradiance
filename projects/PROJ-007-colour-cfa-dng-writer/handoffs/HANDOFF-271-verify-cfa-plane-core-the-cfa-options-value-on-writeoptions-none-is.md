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
  id: HANDOFF-271
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-31
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-102

project:
  id: PROJ-007
  stage: STAGE-035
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

# HANDOFF-271: <Task Title — same as the spec's title>

## Delegation Summary

The PROJ-007 orchestrating session (acting as `architect`) hands `SPEC-102` to a cold
`claude-opus-5` session (acting as `verifier`) for the **verify** cycle. The build merged in
PR 543 (branch `feat/spec-102-cfa-plane-core`, squash commit `5a9dde3` on `main`), and its
handback is in HANDOFF-214. The verify is independent and non-negotiable (`DEC-003`).
Re-derive every check from the spec, `DEC-090` and the code on `main`. Do not take the
builder's report, or this file's, as evidence.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-007-colour-cfa-dng-writer/specs/SPEC-102-cfa-plane-core-the-cfa-options-value-on-writeoptions-none-is.md`
  (the design, the probe, AC1 to AC11, the rule-clause map, the pre-approved moved
  assertions)
- **Decision:** `./decisions/DEC-090-*.md` (proposed; the ship accepts it)
- **Build handback:** HANDOFF-214. Read it last, after you have formed your own view.
- **Verify prompt:** `./projects/PROJ-007-colour-cfa-dng-writer/specs/prompts/SPEC-102-verify.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 15, "During
  verify".

### Decisions that apply

`DEC-090`, `DEC-075` (layout, §5 and §9), `DEC-073` (framings), `DEC-040` (phase origin),
`DEC-078` §7 (tag shapes), `DEC-080` (error types), `DEC-086` (the SDK's phase origin),
`DEC-099` (version tags, the walk of every opcode list), `DEC-051` (error classification).

### Constraints that apply

`no-panics-on-untrusted-input`, `oracle-must-be-shown-red`, `test-before-implementation`,
`provenance-recorded-per-algorithm`, `no-new-top-level-deps-without-decision`,
`one-spec-per-pr`.

**PATCH-008:** no value read or derived from a `-PB` file goes into anything you commit,
this handoff included. Report those three files by name and pass/fail only.

## Expected Deliverables

- A verdict on the SPEC-102 build, with findings labelled `SB-N` (ship-blocking) or `FU-N`
  (follow-up), numbered from 1, written into this handoff's `## Handback`.
- The handback block filled with a real `tokens_total`, then `just handback-sync SPEC-102`.
- A verify PR against `main` from branch `verify/spec-102-cfa-plane-core`. It holds only the
  SPEC-102 handoffs, the spec's cost fields, the timeline and the verify prompt. Leave the
  build's code and tests unchanged.

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold. Attack at least the
following.

1. **The bytes, independently.** Write your own small TIFF builder or reader in a scratch
   directory, from the spec's tag table and `DEC-075`, not from `src/dng/write.rs`. Confirm
   C1, C2 and C3's MD5s and lengths, and every new tag's type, count, value and order.
   Confirm the three pins on `main` are the spec's, unedited.
2. **Mono is unchanged** (AC1). Check in the PR branch's history that the pins landed before
   any `src/` edit, and that no mono pin moved later. Then compare mono writes from
   `5a9dde3^` and `5a9dde3` yourself, over inputs the pins do not cover.
3. **Phase** (AC5, AC4). Re-run the odd-origin fixture, and try origins odd in one axis only
   and all four Bayer phases, at every framing. Watch the two mutants go red.
4. **Refusals and order** (AC6, AC7). Check each reason's kind, that `written_len` and
   `write_into` agree, and that each order fixture really triggers both faults. Check the
   pairing test covers all 81 patterns and that the writer's rule is restated, not a call
   into develop code. Look for an input that panics, overflows or writes a bad file:
   extreme `repeat_dim`, `i32::MIN` in a rational, empty and very long slices.
5. **Held files and dng_validate** (AC8, AC9). Run all ten files at all three framings with
   the corpus and `IRRADIANCE_DNG_VALIDATE` set. Confirm that nothing was skipped, and the
   bar exactly: `StandardCrop` clean, the two whole-area framings the four padding lines
   only. Watch the red-proofs fail. The build patched bytes instead of using a test writer:
   is that as strong as what AC9 asks? Run dng_validate by hand on at least two re-wraps.
6. **Tools** (AC10). `exiftool` and `dnglab`: confirm they ran and did not skip.
7. **AC11.** No allocation (`tests/dng_write_alloc.rs`, whose counter is now per thread:
   does it still catch an allocation? plant one in a scratch copy), determinism,
   `just semver-check-offline 0.3.2 minor`, the error counts, and the `dng_write` fuzz
   target. **Run the fuzz target yourself** for at least 60 seconds and record how long.
   Check that each new seed reaches its named reason.
8. **Mutants.** Pick at least ten rows of the spec's rule-clause map, covering clauses 1 to
   6, and apply each to a scratch copy of the library. Include an order mutant for 33421 and
   33422 against Copyright, and an odd-origin rule that checks only one axis. Judge for
   yourself whether the one claimed equivalent (`ColorMatrix1` fixed at 9) is equivalent.
9. **Moved and changed tests.** `tests/dng_write_corpus.rs` lost helpers to
   `tests/support/writer_tools.rs`. Confirm no existing assertion was weakened, and that
   only the spec's pre-approved assertions moved.
10. **Docs** (clauses 7 and 8, which no test covers). Read the module docs, the new
    rustdoc, the CHANGELOG entry, the provenance row and `DEC-051`'s changed line. Is every
    statement true, and does each claim only what was measured?

### Already known, for the ship

These are recorded so you need not rediscover them. Confirm each one, and say if it is worse
than stated:

- The spec's held-file table gives the wrong `BlackLevel` type for the Canon 5D Mark III,
  Pixel 3a and Pixel 4a. They are `RATIONAL`, not `LONG`. Its refresh note wrongly says
  everything there was measured again. Check the other seven rows' types too.
- The rule-clause map says AC3 catches a tag-order mutant. It cannot: no registered file
  carries Copyright.
- `README.md` still calls the writer monochrome.

Mutants must be crash-safe: copy the crate to a scratch directory, mutate there, run there,
and delete it. Never leave a mutant in the worktree. At the end, `git status` must show no
`src/` or `tests/` changes.

Output exactly ONE of: APPROVED (at commit SHA) / PUNCH LIST / REJECTED.

## Out of Scope

- Fixing anything you find: report a finding, don't fix it.
- Merging, tagging, publishing, or starting the ship.
- `ColorMatrix2`, illuminants and develop equality (SPEC-103), rendering tags (SPEC-104),
  a public options builder from a `Sensor` (SPEC-105), non-Bayer patterns (STAGE-036),
  compression and tiles (STAGE-037).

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
