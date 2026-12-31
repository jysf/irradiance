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
  id: HANDOFF-214
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-11-28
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

# HANDOFF-214: CFA plane core: a 2×2 Bayer CFA plane with `ColorMatrix1` and `AsShotNeutral`, written as tags at every framing

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-102` to a cold `claude-opus-5` session
(acting as implementer) for the **`build`** cycle. The public writer learns to write a 2×2
Bayer CFA plane:
- a borrowed `CfaPattern` on `WriteOptions`;
- `ColorMatrix1` (required with a CFA), `AsShotNeutral`, and an exact `RATIONAL`
  `BlackLevel`;
- the phase kept across every cut;
- `FixBadPixelsConstant` refused under an odd-origin CFA cut.

A write with no CFA stays byte-identical to `main` at the build's base.

**Refreshed 2026-12-31** with the spec, for what landed since the design. Read the spec's
"Refreshed" note first.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-007-colour-cfa-dng-writer/brief.md`.
- **Stage:** `./projects/PROJ-007-colour-cfa-dng-writer/stages/STAGE-035-cfa-plane-core.md`.
- **Spec:** `./projects/PROJ-007-colour-cfa-dng-writer/specs/SPEC-102-cfa-plane-core-the-cfa-options-value-on-writeoptions-none-is.md`.
  The contract is Design §1 to §7, the Implementation Context, AC1 to AC11, the Failing
  Tests and the rule-clause map.
- **Decision:** `./decisions/DEC-090-the-writer-takes-a-borrowed-cfa-pattern-and-colormatrix1-and-keeps-the-cfa-phase-across-a-cut.md`
  (proposed). Items 1 to 8 are the contract for the code and the docs.
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` §5 and §6.

### Decisions that apply

- `DEC-090`: this spec's decision. It covers the API, the tag table, the stage's accepted
  patterns, the phase and the odd-origin list-1 rule, the check order, the dng_validate
  bar, the dropped tags and the camera-name note.
- `DEC-075`:
  - §1 (the layout, unchanged);
  - §3 (versions, amended by `DEC-099`);
  - §5 (list 1 under a cut, amended by DEC-090 item 4; see its dated line);
  - §9 (no allocation).
- `DEC-073`: the framing table; the crop at the whole-area framings is the whole active
  area.
- `DEC-040`: `CFAPattern` and the level repeat are indexed from the `ActiveArea` origin.
- `DEC-078` §7: the reader's shape rules, which the writer mirrors or is stricter than.
- `DEC-080`: the writer's error payload types compile in every build.
- `DEC-086`: the SDK reads `BayerPhase` from the stored plane's origin (why item 4
  exists).
- `DEC-099`: the version tags follow the opcodes, for CFA writes too, and every list is
  walked at every framing. `walk_list` takes list 1's allow-list as an argument, so
  DEC-090 item 4 is one argument at one call site.
- `DEC-069` §6 and `DEC-003`: dng_validate and tier-B files stay local, and tests skip by
  name.

### Constraints that apply

- `no-panics-on-untrusted-input`: `u32::try_from` for every rational written as `RATIONAL`
  and checked arithmetic for rows × cols; the new checks read slices with `.get`.
- `oracle-must-be-shown-red`: AC5's two mutant files, AC9's two patched copies, and the
  negative controls first.
- `test-before-implementation`: write the Failing Tests first and see each fail against
  `main`. The mono pins (AC1) are recorded on `main` in the first commit.
- `provenance-recorded-per-algorithm`: one ledger row (class 1).
- `no-new-top-level-deps-without-decision`: none is needed.

### Prior related work

- SPEC-061 (HANDOFF-175 and HANDOFF-190, the mono writer), SPEC-081 (metadata), SPEC-082 (HANDOFF-193, the preview, and
  the pin-before-edit lesson) and SPEC-094 (follow-ups): `tests/dng_write.rs`,
  `tests/dng_write_corpus.rs`, `tests/support/dng_write_oracle.rs`,
  `tests/support/dng_write_fuzz.rs`.
- SPEC-118 (HANDOFF-238 is its verify): the version rule and its tests in
  `tests/dng_write.rs`, and `dng_write_fuzz::version_rule`.
- SPEC-098 / DEC-086: the `BayerPhase` measurement behind item 4.

### Facts the design probe measured (2026-11-28 at e450c8f, again 2026-12-31 at 95fbf89)

- **All the numbers are in the spec's Implementation Context:**
  - the minimal tag set;
  - the padding rule (an inset of 2 is clean, 1 is not);
  - the ten held files' geometry, patterns and level forms;
  - the dng_validate result per file and framing;
  - the three pre-registered MD5s;
  - the phase oracle with its mutants.
- **The pins come from an independent builder** that reproduces the mono pin
  `fb81830e8abeee795eb1c5ecb660209f` byte for byte. If C1, C2 or C3 misses, dump IFD0 entry
  by entry against DEC-090 item 2's table (type, count, value, out-of-line offset) and
  report. Never edit a pin.
- **dng_validate:** `IRRADIANCE_DNG_VALIDATE=~/PSeven/experiments/crustimg_redo_plus/tools/dng_sdk/build/dng_validate`.
  It is outside the repo, so never commit it or its outputs.
- **Corpus:** `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`.
  **Never copy any `-PB` file, re-wrap or SDK output into the repo, a fixture, a seed or
  CI.** Since PATCH-008 that covers values too: no MD5, level or count from a `-PB` file
  goes into the code or tests. Reach the files through `Manifest::entry`, and run
  `just pb-guard`.
- **wasm:** `scripts/wasm-check.sh` already builds the library with `--features write`, so
  it needs no change.

### Watch-outs found at design

- `tests/error_kind.rs::every_variant_classified` enumerates `Error`, so it must gain
  `UnsupportedCfaForWriting`. Its counts move from 91 to 92 variants and from 31 to 32
  `Unsupported`; recount if another spec adds a variant first.
- The module docs' first line says "The mono `u16` DNG writer". Reword it, and update the
  checks-order paragraph to DEC-090 item 5's sequence.
- `RATIONAL` values come from `Rational { num: i32, den: i32 }`. Check positivity before
  converting, and never use `as`.
- With `cfa: None` the new code must emit nothing. The new slots stay `None` and
  Photometric stays 34892. AC1's pins are the proof.

## Expected Deliverables

- Code and docs implementing SPEC-102's Acceptance Criteria (Design §1 to §7), including
  the module docs' "Tags not written" and "Camera name" paragraphs (DEC-090 items 7 and 8).
- Every Failing Test written first and seen failing against `main`, then passing.
- The rule-clause map's mutants, each with the test that turned red (the order mutants
  first). The one equivalent mutant is named as such.
- AC9 run locally with `IRRADIANCE_DNG_VALIDATE` set, and AC10 with exiftool and dnglab,
  with the per-file results in the handback.
- `CHANGELOG.md` `[Unreleased]` Added: the CFA writer core, the four fields, `CfaPattern`,
  the new reasons and variant, and the odd-origin list-1 refusal.
- `docs/provenance-ledger.md`: one row.
- A PR against `main` from branch `feat/spec-102-cfa-plane-core`, referencing HANDOFF-214,
  SPEC-102, STAGE-035, PROJ-007, DEC-090, DEC-075, DEC-073, DEC-040, DEC-078, DEC-080 and
  DEC-099.

## Out of Scope

- Non-Bayer patterns, other plane colours, `CFALayout` other than 1 (STAGE-036).
- Every other colour tag, develop equality and the digest (SPEC-103).
- The rendering and profile tags and `LinearizationTable` (SPEC-104).
- A public from-sensor builder (SPEC-105).
- Compression, tiles (STAGE-037).
- Rewriting `CFAPattern`, `BayerPhase` or any opcode list, and insetting the crop.
- Any change to the reader, the develop or `DEVELOP_VERSION`.
- Committing, copying or redistributing any `-PB` file, written re-wrap or dng_validate
  output.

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
