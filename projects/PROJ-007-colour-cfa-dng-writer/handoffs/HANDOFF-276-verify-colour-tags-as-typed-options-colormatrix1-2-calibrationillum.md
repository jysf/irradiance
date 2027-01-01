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
  id: HANDOFF-276
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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

# HANDOFF-276: Verify the remaining colour tags as typed options in the DNG writer

## Delegation Summary

The PROJ-007 orchestrating session (acting as `architect`) hands `SPEC-103` to a cold
session (acting as `verifier`) for the **verify** cycle. The build is PR 553, branch
`feat/spec-103-colour-tags`, head `51a92b5`. It was **open, not merged**, when this was
written, with all 28 CI checks green. Its base is `d6b9fd8` on `main`. The verify is
independent and non-negotiable (`DEC-003`). Re-derive every check from the spec, `DEC-109`
and the code at `51a92b5`. Do not take the builder's report, or this file's, as evidence.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-007-colour-cfa-dng-writer/specs/SPEC-103-colour-tags-as-typed-options-colormatrix1-2-calibrationillum.md`
  (the design, the measurements, AC1 to AC10, the rule-clause map, the pre-approved moved
  assertions)
- **Decision:** `./decisions/DEC-109-*.md` (proposed; the ship accepts it)
- **Build handback:** HANDOFF-274. Read it last, after you have formed your own view.
- **Verify prompt:** `./projects/PROJ-007-colour-cfa-dng-writer/specs/prompts/SPEC-103-verify.md`
- **The sibling's verify:** HANDOFF-271, for the shape of a good one.
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 15, "During
  verify".

### Decisions that apply

`DEC-109`, `DEC-090` (the CFA writer these options extend), `DEC-078` §7 (the reader's shape
rules), `DEC-076` (what the develop does with each tag), `DEC-073` (framings), `DEC-075` §9
(no allocation), `DEC-081` §2 (empty strings), `DEC-099` (version tags).

### Constraints that apply

`no-panics-on-untrusted-input`, `oracle-must-be-shown-red`, `test-before-implementation`,
`provenance-recorded-per-algorithm`, `no-new-top-level-deps-without-decision`,
`one-spec-per-pr`.

**PATCH-008:** no value read or derived from a `-PB` file goes into anything you commit,
this handoff included. Report those three files by name and pass/fail only.

## Expected Deliverables

- A verdict on the SPEC-103 build, with findings labelled `SB-N` (ship-blocking) or `FU-N`
  (follow-up), numbered from 1, written into this handoff's `## Handback`.
- The handback block filled with a real `tokens_total`, then `just handback-sync SPEC-103`.
- A verify PR from `verify/spec-103-colour-tags`, opened as the verify prompt's step 4 says.
  It holds only the SPEC-103 handoffs, the spec's cost fields, the timeline and the verify
  prompt. Leave the build's code and tests unchanged.

### The verify contract

You are **not** the agent that implemented this. Review it cold. Attack at least the
following.

1. **The bytes, independently** (AC2, AC3). Write your own small TIFF builder or reader in a
   scratch directory, from `DEC-109` item 1's table, the spec's constants and `DEC-075`, not
   from `src/dng/write.rs`. Confirm D1, D2 and D3's MD5s and lengths, and every new tag's
   type, count, value and order. Confirm the pins in the tests are the spec's. Then compare
   your builder with the writer on random files that give random subsets of the ten options.
2. **Nothing else moves** (AC1). Compare writes from `d6b9fd8` and `51a92b5` over inputs the
   pins do not cover, mono and CFA, none of the ten given: same bytes or same error. Include
   the existing strings, because their checks now go through a helper shared with the
   signatures.
3. **Refusals and order** (AC5). Check each new refusal's kind, and that `written_len` and
   `write_into` agree. Check that each chain fixture really holds every fault at once and
   ends at the orientation check. Look for an input that panics, overflows or writes a bad
   file: `i32::MIN` in a matrix, `u32::MAX` in `AnalogBalance`, empty
   and very long slices, a 1024-byte signature, control characters and NUL in a signature.
   Confirm that no error reason was added or renumbered.
4. **Each field reaches its own tag** (AC2, AC4, AC6). Confirm `Expected` in
   `tests/support/dng_write_oracle.rs` is built from the inputs and never from the writer.
   Check that AC6's hand-built sensor is written out from constants, not parsed from the
   file under test, and that each red-proof fails for the reason it names.
5. **Held files and develop equality** (AC7). Run all ten at all three framings with the
   corpus set, and confirm nothing was skipped. Confirm the two `FullActiveArea` exceptions
   are confined to the outermost 3 rows and columns, **with a comparison you write
   yourself**, and that both vanish when the source's plane is cut. Read the edge comparison:
   could it pass on a file it should fail? Is it applied only at `FullActiveArea`, and only
   where the plane was cut?
6. **dng_validate and exiftool** (AC8, AC9). Run with `IRRADIANCE_DNG_VALIDATE` set. The bar
   is exact: `StandardCrop` clean, the two whole-area framings the four padding lines only.
   Run dng_validate by hand on D1 to D3 and at least two re-wraps. Confirm the exiftool test
   ran and did not skip. Judge dng_validate by its output: its exit code is not reliable.
7. **The four written-anyway inputs** (`DEC-109` item 3). Write each, and confirm that
   dng_validate says what the docs say it does. Confirm `AsShotWhiteXY` (50729),
   `RawImageDigest` (50972) and `NewRawImageDigest` (51111) can never appear.
8. **AC10.** No allocation: plant one on the new path in a scratch copy and see the test
   fail. Determinism, `just semver-check-offline 0.3.2 minor`, and the `dng_write` fuzz
   target. **Run the fuzz target yourself** for at least 60 seconds and record how long.
   Confirm every seed older than this PR decodes to the same case as on `d6b9fd8`, that no
   old seed has flag bit 7 set, and that each new seed reaches its named outcome.
9. **Mutants.** Pick at least twelve rows of the spec's rule-clause map, covering clauses 1,
   2, 3, 5 and 6, order mutants first. Add at least three of your own that the map does not
   list. Judge for yourself whether the one claimed equivalent (`ColorTagCount` with the
   counts fixed at 9 and 3) is equivalent.
10. **Moved and changed tests.** `tests/dng_write_cfa_corpus.rs` lost helpers to
    `tests/support/held_colour.rs`. Confirm no existing assertion was weakened, and that only
    the spec's pre-approved assertions moved. `cfa_options_from_sensor` now gives SPEC-102's
    corpus tests the full set: do they still test what SPEC-102 needs?
11. **Docs.** Read the module docs, the new rustdoc, `Framing::FullActiveArea`'s docs, the
    README example, the CHANGELOG entry and the provenance row. Is every statement true, and
    does each claim only what was measured?

### Already known

These are recorded so you need not rediscover them. Confirm each one, and say if it is worse
than stated:

- The spec says dng_validate's exit code is 0 on an Error line. That was measured for the
  digests only. The build saw a nonzero one for a missing `ColorMatrix1`.
- Two lint fixes in the new test files came after the build's full run, which then reran only
  those two files. CI ran everything at `51a92b5`, but without the corpus or dng_validate, so
  your own full run is the first one at the final commit with both.
- The Q2 stores 32 columns outside its active area and is still equal at `FullActiveArea`.
  The reason was never traced. Trace it if it is cheap, because `DEC-109` item 6's rule
  should explain it.
- `docs/future-plans.md` still mentions only SPEC-102. The ship does that.
- Changing `HANDOFF-274`'s placeholder title is part of this branch.

Mutants must be crash-safe: copy the crate to a scratch directory, mutate there, run there,
and delete it. Never leave a mutant in the worktree. At the end, `git status` must show no
`src/` or `tests/` changes.

Output exactly ONE of: APPROVED (at commit SHA) / PUNCH LIST / REJECTED.

## Out of Scope

- Fixing anything you find: report a finding, don't fix it.
- Merging, tagging, publishing, pushing to `feat/spec-103-colour-tags`, or starting the ship.
- Rendering and profile tags and `RawDataUniqueID` (SPEC-104), a public options builder from a
  `Sensor` (SPEC-105), non-Bayer patterns (STAGE-036), compression and tiles (STAGE-037).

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
