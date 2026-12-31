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
  id: HANDOFF-272
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-31
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-130

project:
  id: PROJ-008
  stage: STAGE-047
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

# HANDOFF-272: Build SPEC-130, tunable Hable constants

## Delegation Summary

`claude-opus-5` (acting as `architect`, the SPEC-130 orchestrating session) hands `SPEC-130`
to `claude-opus-5` (acting as `implementer`, a separate Claude Code session in its own
worktree) for the **build** cycle. The task is to add `HableConstants` and
`ToneMapOptions::hable`, check the constants, and evaluate non-default sets in the general
form with an exact `F·C`, exactly as `DEC-108` fixes, while Hable at the default constants and
every other existing output stay bit-identical.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/brief.md`
- **Stage:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/stages/STAGE-047-tunable-hable-constants.md`
- **Spec:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-130-tunable-hable-constants.md`.
  The contract is its rule, the design probe, AC1 to AC12, the failing tests (with the oracle
  and mutant definitions), the rule-clause map, the distinguishing fixtures and the moved
  assertions.
- **Decision:** `./decisions/DEC-108-hable-constants-are-a-checked-option-in-a-general-form-with-an-exact-f-times-c.md`
  (proposed; it is accepted at ship).
- **Build prompt:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/prompts/SPEC-130-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 5's measured
  toolchain table.

### Decisions that apply

- `DEC-108`, the rule itself:
  - `ToneMapOptions::hable: HableConstants` (six `f64` fields, `#[non_exhaustive]`, default
    the post's values), read only under `ToneMapCurve::Hable`;
  - checks A, B, D, F in `[2⁻²⁴, 2²⁴]`, C in `[2⁻²⁴, 1]`, E in `[0, 2²⁴]`, then `E < F·C`,
    in that order, third in the refusal order, with `Error::InvalidHableConstant`;
  - at exactly the defaults, `DEC-107`'s integer form; otherwise
    `g(t) = (t * (p * t + q)) / (t * (A * t + B) + df)` with `p = (F - E) * A`,
    `q = ((fch - E) + fcl) * B` from the exact `two_product(F, C)`, and `df = D * F`;
  - `TONE_MAP_VERSION` stays `"1"`.
- `DEC-107` (Hable's default rule, unchanged), `DEC-089` (the entry, options, ranges and
  refusals, extended by one step), `DEC-058` (`#[non_exhaustive]` options built from
  `Default`), `DEC-051` and `DEC-016` (the new variant's kind, and the table's count rule),
  `DEC-033` (basic-operations `f64` determinism), `DEC-009` (a red-proof needs a negative
  control), `DEC-021` (the in-process oracle red-proof shape).

### Constraints that apply

- `test-before-implementation`, `oracle-must-be-shown-red`: the failing tests land first,
  against a stub, and are seen red. The oracle's red-proof runs the designed mutants
  in-process, with exact counts.
- `no-panics-on-untrusted-input`: no indexing (`clippy::indexing_slicing` is deny), no
  `unwrap` in the library. AC8's sweep is the fuzz substitute.
- `provenance-recorded-per-algorithm`: the spec's draft, appended to the existing Hable row.
- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty; no dev-dep is
  needed (the double-double oracle is a few dozen lines in the test).
- `one-spec-per-pr`, `library-not-application`.

### Prior related work

- `SPEC-127` (shipped, PRs 534, 536, 539, 542): Hable, its tests, oracle and hashes are the
  shapes to copy. Its build stub had the variant already, so a test it expected red started
  green; here every new test's red is stated in the spec.
- `SPEC-101` (shipped): the tone map's refusal tests and the no-panic sweep. `Error` has no
  `PartialEq`, so assert refusals with `matches!`-style helpers, as `tests/tone_map.rs` does.

## Expected Deliverables

- Every failing test in SPEC-130's `## Failing Tests` passes, with AC4's exact counts. The
  moved assertions are edited as listed there, and no other existing expected value changes
  (AC11).
- `HableConstants`, `ToneMapOptions::hable`, `Error::InvalidHableConstant` with its `Display`
  and kind, the checks, the private `two_product` and general form, the switch in the Hable
  arm, the rustdoc (AC12), two determinism hashes recorded on arm64 with their red-proofs
  (AC10), the `docs/determinism.md` row and section, the provenance row's addition, the
  `DEC-051` sentence, and the CHANGELOG entry under Unreleased.
- A PR against `main` from branch `feat/spec-130-tunable-hable`. Its description lists this
  handoff, the spec, the stage, the project, `DEC-108` and the decisions above, "new DEC: none
  (DEC-108 was proposed at design)", the provenance addition, the oracle layer with its
  red-proof counts, the conditional rows of AC10 with the counts the build measured, and why
  `TONE_MAP_VERSION` stays `"1"`.
- The gates, run and named in the handback:
  - `just test` (never `just test --all-features`; the recipe already passes it);
  - `just lint`, `just lint-ci`, `just lint-no-allow`, `just fmt-check`;
  - `just doc-check`, plus stable `cargo doc` with `-D warnings` (CI's rustdoc is newer than
    the local nightly `doc-check` uses);
  - `just wasm-check`, `just msrv`, `just validate`, `just decisions-index` (no diff expected);
  - `just semver-check-offline 0.3.2 patch` (the 0.3.2 baseline is in the local cache; the
    design ran it on a stub of this API: 229 pass on both feature sets).

## Out of Scope

- Any change to the Reinhard arm, `ToneMapCurve`, the default output of either curve, the
  `f32` encoders, the committed tables, `develop_into` or any existing determinism hash.
- Presets, a constructor, a curve editor, other constants, AgX, a luminance mode.
- A numeric GPU tolerance in the docs, threading, SIMD or a fuzz target.
- Release prep (version bump, tag, publish), and the brief.
- `SPEC-102` (PROJ-007, the Bayer CFA writer) and `src/dng/`, in flight on another workstream.
  It may also touch `CHANGELOG.md` and `docs/provenance-ledger.md`; rebase rather than
  resolve its hunks by hand, and keep to this spec's lines.

## Watch-outs (read before the first edit)

- Write the tests first, against a stub that compiles but is wrong: `HableConstants` with its
  default and the `hable` field exist, `InvalidHableConstant` exists, but no constant is
  checked and the Hable arm ignores the constants (that is T1), and `two_product` returns
  `(a * b, 0.0)`. Run the tests, keep the red output for the handback, and commit them alone
  before implementing. Name which new tests pass against that stub and why; the spec says some
  will (AC1's pinned inputs are the defaults' own output).
- Keep the default arm SPEC-127's code, byte for byte. `HABLE_COMMITTED` must not move.
- Write the general form and `two_product` in exactly the given order. Do not use `mul_add`:
  unlike the integer form, contracting this form moves outputs (the spec's probe: 1,823 at
  K1 (1, 11.2)).
- AC4's counts were measured with the oracle and mutants written as the spec gives them, on the
  oracle's existing `inputs()`. If a count differs, report it as a finding. Do not edit the
  spec's number or add inputs.
- AC10 has three conditional rows (T2 on `[1]`, FMA, and the general form at the defaults
  against `HABLE_COMMITTED`). Report each count; a row whose mutant changes no hash sample is a
  finding and is dropped, never made to fail by adding inputs.
- K6's E is `0.03 * (1.0 - 1.0 / 1_099_511_627_776.0)`. Build it that way in every test.
- Record the determinism constants once, on this arm64 Mac. The x86_64 CI leg checks them. A
  disagreement on CI is a finding, not a re-record.
- Measure any number you write into a doc.
- Commit message bodies must be plain prose, with no code tokens such as attribute syntax,
  arrows, `::` paths or double-dash flags, or the push is rejected. Reword rather than retry.
  Use `/usr/bin/git`, not `rtk git`, and stage explicit paths.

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

## Handback` section below.** An unfilled handback is an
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
