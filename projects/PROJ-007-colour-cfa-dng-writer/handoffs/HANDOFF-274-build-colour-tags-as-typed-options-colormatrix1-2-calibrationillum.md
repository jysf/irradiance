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
  id: HANDOFF-274
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6     # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-31
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-103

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

# HANDOFF-274: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5-6` (acting as architect) hands `SPEC-103` to a cold session (acting as
implementer) for the **`build`** cycle. The DNG writer gains the ten remaining colour tags
as typed options, so that a re-wrapped colour DNG develops like its source. There is no new
error reason, and a write that gives none of the ten stays byte-identical to `main`.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-007-colour-cfa-dng-writer/brief.md`.
- **Stage:** `./projects/PROJ-007-colour-cfa-dng-writer/stages/STAGE-035-cfa-plane-core.md`.
- **Spec:** `./projects/PROJ-007-colour-cfa-dng-writer/specs/SPEC-103-colour-tags-as-typed-options-colormatrix1-2-calibrationillum.md`.
  Design, Implementation Context, AC1 to AC10, Failing Tests and the rule-clause map are
  the contract.
- **Decision:** `./decisions/DEC-109-the-writer-takes-the-full-dual-illuminant-colour-set-checks-shape-only-and-writes-no-raw-digest.md`
  (proposed).
- **The shipped sibling:** SPEC-102 in `specs/done/`, and its handback in HANDOFF-214.
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` §5 and §6.

### Decisions that apply

- `DEC-109`: the fields, the checks, what is deliberately not checked, and the one place
  where develops may differ.
- `DEC-090`: the CFA writer these options extend (items 2, 5 and 6).
- `DEC-078` §7: the reader's shape rules, which the writer mirrors or is stricter than.
- `DEC-076`: what the develop does with each tag, including the signature rule.
- `DEC-073` and `DEC-075` §9: the framing table, and no allocation.
- `DEC-081` §2: an empty string writes an empty tag.
- `DEC-099`: the version tags, unchanged here.

### Constraints that apply

- `no-panics-on-untrusted-input`: checked arithmetic for colours × colours and × 3.
- `oracle-must-be-shown-red`: the red-proofs of AC6 and AC7, negative controls first.
- `test-before-implementation`: see each Failing Test fail against `main` first.
- `provenance-recorded-per-algorithm`: one ledger row, class 1.

### Watch-outs found at design

- **The develop cannot see everything.** It is unchanged when both signatures are missing,
  and `AnalogBalance` is 1, 1, 1 wherever a held file has it. Only the round trip and the
  synthetic D1 cover those.
- **`FullActiveArea` is not equal on two files.** The 5D3 and the D300S differ from their
  source in the outermost 3 rows and columns. That is expected (DEC-109 item 6). A
  difference anywhere else is a bug: report it, do not widen the bound.
- **If a pin misses,** dump IFD0 entry by entry against DEC-109 item 1's table and report.
  Never edit a pin.
- **New enum variants go last.** None is planned. If one is needed, put it at the end of
  `WriteInputError`, and run `just semver-check-offline 0.3.2 minor` early.
- **`-PB` files:** nothing read or derived from them goes into the repo (PATCH-008). Reach
  them through `Manifest::entry`, and run `just pb-guard`.
- **Long runs.** The develop tests read ten large files at three framings. Keep one test
  per file, and run independent test targets side by side, no more than four at a time.

## Expected Deliverables

- Code, docs and tests meeting SPEC-103's Acceptance Criteria.
- The rule-clause map's mutants, each with the test that turned red.
- AC7 per file and framing, and AC8 and AC9, run locally with the corpus, dng_validate and
  exiftool. The handback gives the results.
- `CHANGELOG.md` and one `docs/provenance-ledger.md` row.
- A PR against `main` from `feat/spec-103-colour-tags`, referencing HANDOFF-274, SPEC-103,
  STAGE-035, PROJ-007, DEC-109, DEC-090, DEC-078, DEC-076, DEC-073, DEC-075, DEC-081 and
  DEC-099.

## Out of Scope

- `AsShotWhiteXY`, any raw digest, and `RawDataUniqueID`.
- Checking illuminant pairs, matrix inverses or the D50 rule.
- The rendering and profile tags (SPEC-104), and a public from-sensor builder (SPEC-105).
- Any change to the reader, the develop or `DEVELOP_VERSION`.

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
