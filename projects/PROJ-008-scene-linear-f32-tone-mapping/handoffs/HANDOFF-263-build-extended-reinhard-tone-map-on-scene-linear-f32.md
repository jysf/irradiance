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
  id: HANDOFF-263
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-27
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

# HANDOFF-263: Build SPEC-101, extended Reinhard tone map on scene-linear f32

## Delegation Summary

`claude-opus-5` (acting as `architect`, the orchestrating session) hands `SPEC-101` to
`claude-opus-5` (acting as `implementer`, a separate Claude Code session in its own worktree) for the **build**
cycle: add `tone::tone_map_f32_into`, its options, its three refusals and extended Reinhard,
in the shape `DEC-089` fixes, with no change to anything that exists today.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/brief.md`
- **Stage:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/stages/STAGE-039-tone-map-core.md`
- **Spec:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-101-extended-reinhard-tone-map-on-scene-linear-f32.md`
  (the rule, the design probe, the ACs, the failing tests, the rule-clause map, the
  distinguishing fixtures M1 to M13 and the moved assertions are the contract)
- **Decision:** `./decisions/DEC-089-the-scene-linear-tone-map-is-extended-reinhard-per-channel-in-basic-operations-f64-and-refuses-non-finite-input.md`
- **Build prompt:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/prompts/SPEC-101-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 5's measured
  toolchain table.

### Decisions that apply

- `DEC-089` (this repo's `/decisions/`) the rule: extended Reinhard (Eq. 4) per channel, in
  basic-operations `f64` with one final cast, the check order, the closed parameter range
  `[2^-24, 2^24]`, the default white point 4.0 through `white_point: None`, no clamp after the
  formula, `TONE_MAP_VERSION = "1"`.
- `DEC-025` (the sRGB OETF is "the tone curve", which is why the enum is `ToneMapCurve`);
  `DEC-016` (writes a caller-owned buffer); `DEC-051` (every new `Error` variant gets a
  `kind` row in the wildcard-free match; all three are `CallerError`); `DEC-058` (a
  `#[non_exhaustive]` options struct whose `Default` is the documented default); `DEC-079`
  (the unclamped `f32` plane this maps); `DEC-033` (the committed-constant `f64` pipeline
  precedent); `DEC-009` (a red-proof needs a negative control); `DEC-021` (the in-process
  oracle red-proof shape, as in `tests/tone_oracle.rs`).

### Constraints that apply

- `test-before-implementation`, `oracle-must-be-shown-red`: the failing tests land first,
  against stubs, and are seen red; the oracle's red-proof runs the designed faults in-process.
- `no-panics-on-untrusted-input`: no indexing (`clippy::indexing_slicing` is deny), no
  `unwrap`; the AC7 sweep is the fuzz substitute (`DEC-089` section 6: no fuzz target).
- `provenance-recorded-per-algorithm`: one ledger row, class 2 (a published paper, no
  implementation read), recording the per-channel deviation and the 4.0 default.
- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty; no dev-dep is
  needed.
- `one-spec-per-pr`, `library-not-application`.

### Prior related work

- `SPEC-019` (the `tone` module and its tables), `SPEC-093` (the developed mix, the latest
  `f32` consumer), `tests/tone_oracle.rs` (the oracle shape to copy).

## Expected Deliverables

- Every failing test in SPEC-101's `## Failing Tests` passing, with the moved assertions
  edited as listed there and no other existing expected value changed (AC9).
- The new public items, the three `Error` variants with `Display` and `kind` rows, the
  rustdoc contract (AC11), the widened source scan, the two determinism hashes recorded on
  arm64, the determinism and provenance doc rows, and the CHANGELOG entry.
- A PR against `main` from branch `feat/spec-101-extended-reinhard-tone-map`, whose
  description lists this handoff, the spec, the stage, the project, `DEC-089` and the
  decisions above, "new DEC: none", the provenance row, and the oracle layer and red-proof.
- Gates run and named in the handback: `just test` (never `just test --all-features`; the
  recipe already passes it), `just lint`, `just lint-ci`, `just lint-no-allow`,
  `just fmt-check`, `just doc-check`, `just wasm-check`, `just msrv`, `just validate`, and
  `just semver-check-offline 0.3.1 patch` if that baseline is cached (if it is not, say so;
  do not download).

### If `cycle: verify` — the verify contract

(Not this handoff; the verify handoff is written at the build's end.)

## Out of Scope

- The sRGB encoders for `[0, 1]` `f32` and Hable (the stage's later specs).
- Any change to an existing `tone` function, the committed tables, `develop_into`, any
  existing determinism hash or `DEC-018`.
- An in-place form, threading, SIMD, a fuzz target, auto-exposure, a luminance mode.
- Renaming anything in SPEC-101 or the stage, including its "SPEC-102" wording (see the
  stage's ID note).

## Watch-outs (read before the first edit)

- Write the tests first against stubs that compile but return wrong values (for example
  `Ok(())` writing nothing, and constants set to wrong values where a test pins them); run
  them and keep the red output for the handback; commit them alone before implementing.
- Write rule 2 in exactly the given operation order. The hashes pin it; reordering
  `(l * (1.0 + l / (w * w))) / (1.0 + l)` changes bits.
- Use `x <= 0.0`, not `!(x > 0.0)`. Scan with `src.iter().position(|v| !v.is_finite())`
  before any write; write with a `zip`.
- The determinism constants are recorded once, on this arm64 Mac; the x86_64 CI leg checks
  them. Say so in the handback. A disagreement on CI is a finding, not a re-record.
- Commit message bodies: plain prose, no code tokens such as attribute syntax, arrows or
  double-dash flags, or the push is rejected; reword rather than retry. Use `/usr/bin/git`,
  not `rtk git`. Stage explicit paths.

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
