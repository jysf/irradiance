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
  id: HANDOFF-280
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-31
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-132

project:
  id: PROJ-002
  stage: STAGE-049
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
---

# HANDOFF-280: Build SPEC-132, report `BaselineExposure` and `NoiseProfile` on `Sensor`

## Delegation Summary

`claude-opus-5` (acting as `architect`) hands `SPEC-132` to `claude-opus-5` (acting as `implementer`, a separate
Claude Code session in its own worktree) for the **build** cycle. The task is to add three report-only fields to
`Sensor`, two small types, three tag constants and one stops helper, in the shape `DEC-110` fixes. No existing
output may change by a bit.

**Start only when** the design PR (SPEC-132, DEC-110, STAGE-049, this file) is merged to `main`.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-002-bayer-colour-develop/brief.md`
- **Stage:** `./projects/PROJ-002-bayer-colour-develop/stages/STAGE-049-report-exposure-and-noise-metadata.md`
- **Spec:** `./projects/PROJ-002-bayer-colour-develop/specs/SPEC-132-report-baselineexposure-and-noiseprofile-on-sensor.md`.
  The contract is AC1 to AC15, the failing tests, the rule-clause map, mutants M1 to M16 and the probed values in
  `## Implementation Context`.
- **Decision:** `./decisions/DEC-110-sensor-reports-baselineexposure-and-noiseprofile-verbatim-and-never-applies-them.md`
  (proposed; accepted at ship).
- **Build prompt:** `./projects/PROJ-002-bayer-colour-develop/specs/prompts/SPEC-132-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-110`: the fields, types, IFD precedence, malformed classes, the helper's arithmetic, and "report only".
- `DEC-012`, `DEC-015`: interpretation-class tags cost their field alone; record a tag only when its value was lost.
- `DEC-049`: `Sensor` is sealed `#[non_exhaustive]`, so new fields are additive; `test_fixture` is how tests build one.
- `DEC-078` §7.1: count-0 and zero-denominator shapes are malformed. Its develop refusal does **not** apply here.
- `DEC-033`: basic-operations `f64`, no fused multiply-add.
- `DEC-089` §4: the tone exposure range the rustdoc cites.

### Constraints that apply

- `test-before-implementation`, `oracle-must-be-shown-red`: tests land first against a stub and are seen red; the
  oracle ships with its red-proof and control.
- `no-panics-on-untrusted-input`: no indexing, no `unwrap`, no unchecked arithmetic in `src/`; the `DOUBLE` reader
  checks type, caps count and bounds the payload before reading.
- `provenance-recorded-per-algorithm`: one ledger row, class 1. No RAW engine's source may be read.
- `library-not-application`: no I/O in `src/`; exiftool runs only from tests.
- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty.
- `one-spec-per-pr`.

### Prior related work

- `SPEC-026` (the colour metadata on `Sensor` and its exiftool oracle, the pattern to copy).
- `SPEC-089` (the shape rules `ifd0_colour_rationals` implements).
- `SPEC-081` (the writer's `BaselineExposure`; AC15 reads it back).
- `SPEC-104` (PROJ-007, PR 558): writes `NoiseProfile` and added `NoiseFunction` to `src/ifd.rs`. Reuse
  it; do not touch the writer.

## Expected Deliverables

- Every test in SPEC-132's `## Failing Tests` passes; no existing assertion moves.
- The fields, types, constants, helper, `doubles`, `irr ifd` lines, fuzz calls and three seeds, the ledger row, the
  `CHANGELOG.md` entry and the committed exiftool fixture.
- A PR against `main` from `feat/spec-132-exposure-noise-metadata`. Its description lists this handoff, the spec,
  stage, project and decisions, "new DEC: none (DEC-110 was proposed at design)", the provenance row, the red-first
  evidence and the M1 to M16 results.
- The gates, run and named in the handback:
  - `just test` (no extra arguments; it already passes the all-features flag), with `$IRRADIANCE_CORPUS_DIR` set;
  - `just lint`, `just lint-ci`, `just lint-no-allow`, `just lint-fuzz`, `just fmt-check`;
  - `just doc-check`;
  - `just wasm-check`, `just msrv`, `just validate`, `just decisions-index --check`;
  - `just semver-check-offline` against the newest cached released baseline, `minor`. Name it. Do not download one;
  - `just fuzz-seeds`, then the `ifd` target for 60 seconds.

## Out of Scope

- Applying either value, computing `2^ev`, filling in defaults.
- `BaselineNoise`, `BaselineSharpness`, `LinearResponseLimit`, extra profile IFDs.
- `src/dng/` (the writer) and SPEC-104; `tests/` files of SPEC-131 (PR 552).
- Adding the three Leica PB files to the manifest.

## Watch-outs (read before the first edit)

- **Exposure is compared as a rational, not a decimal.** exiftool's `-n` decimal for the K-3 III is rounded; parse
  the `(num/den)` from `-v2`.
- **The corpus cannot separate IFD precedence.** Its two `NoiseProfile` copies are equal; M4 is caught only by the
  synthetic `noise_profile_sensor_ifd_wins`.
- **Stubs that satisfy "None".** AC2, AC3, AC6 and AC10 are green on a stub by design; their teeth are the mutants.
  Record each mutant's red in the handback.
- **`ColorPlanes` is already computed.** Reuse the `color_planes` value in `sensor()`; do not recompute it.
- **Line numbers** were read at `0141b4f9`. If more writer work has merged since, find the code by name.
- **`NoiseFunction` already exists** (`src/ifd.rs:679`). Do not redefine it.
- **Corpus files are read only.** Put no photograph's path or location in the repo beyond the manifest paths
  already committed.
- Commit bodies are plain prose with no code tokens, or the push is rejected. Use `/usr/bin/git` and stage explicit
  paths.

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
