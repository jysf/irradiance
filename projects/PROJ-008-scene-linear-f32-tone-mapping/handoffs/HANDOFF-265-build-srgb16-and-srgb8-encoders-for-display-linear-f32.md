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
  id: HANDOFF-265
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-29
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-128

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

# HANDOFF-265: Build SPEC-128, sRGB16 and sRGB8 encoders for display-linear f32

## Delegation Summary

`claude-opus-5` (acting as `architect`, the STAGE-039 orchestrating session) hands `SPEC-128`
to `claude-opus-5` (acting as `implementer`, a separate Claude Code session in its own worktree)
for the **build** cycle. The task is to add `tone::encode_srgb16_from_f32_into` and
`tone::encode_srgb8_from_f32_into`, a private quantiser and one `Error` variant, in the shape
`DEC-105` fixes. Nothing that exists today may change.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/brief.md`. The brief
  and the stage call this spec "SPEC-102". Read that as SPEC-128; the stage's "Spec IDs" note
  explains why.
- **Stage:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/stages/STAGE-039-tone-map-core.md`
- **Spec:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-128-srgb16-and-srgb8-encoders-for-display-linear-f32.md`.
  The contract is its rule, the design probe, AC1 to AC10, the failing tests, the rule-clause
  map, the distinguishing fixtures M1 to M10 and the moved assertions.
- **Decision:** `./decisions/DEC-105-the-display-linear-f32-srgb-encoders-quantise-to-u16-round-half-up-in-f64-clamp-to-0-1-and-refuse-non-finite-input.md`
  (proposed; it is accepted at ship).
- **Build prompt:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/prompts/SPEC-128-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 5's measured
  toolchain table.

### Decisions that apply

- `DEC-105`, the rule itself:
  - length first, then non-finite input at the lowest index, with nothing written before
    both checks pass;
  - `x <= 0 → 0`, `x >= 1 → 65535`, otherwise `(f64::from(x) * 65535.0 + 0.5) as u16`;
  - both encoders look `q` up in the existing tables;
  - one new `CallerError` variant, `NonFiniteSrgbEncodeInput { index }`;
  - `TONE_MAP_VERSION` now names the quantiser too, and stays `"1"`.
- `DEC-089` (the tone map whose output this encodes, and the refusal shape to copy);
  `DEC-018` (`u16` full scale, round half up); `DEC-025` (the committed tables, which do not
  change); `DEC-016` (writes a caller-owned buffer); `DEC-051` (every new `Error` variant gets
  a `kind` row in the wildcard-free match); `DEC-009` (a red-proof needs a negative control);
  `DEC-021` (the in-process oracle red-proof shape).

### Constraints that apply

- `test-before-implementation`, `oracle-must-be-shown-red`: the failing tests land first,
  against stubs, and are seen red. The oracle's red-proof runs the designed mutants in-process.
- `no-panics-on-untrusted-input`: no indexing (`clippy::indexing_slicing` is deny) and no
  `unwrap`. The AC6 sweep is the fuzz substitute.
- `provenance-recorded-per-algorithm`: one ledger row, class 1, our own arithmetic, with no
  implementation read.
- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty, and no dev-dep is
  needed.
- `one-spec-per-pr`, `library-not-application`.

### Prior related work

- `SPEC-101` (shipped, PR 524): `tone_map_f32_into`, its refusal tests, its oracle and its
  hashes are the shapes to copy. Its build handback notes two things that apply here:
  - `Error` has no `PartialEq`, so assert with `matches!`-style helpers.
  - The `error_kind` row lands with the stub variant, so that test is green at the
    tests-first commit. That is expected; say so in the handback.
- `SPEC-019` (the tables and `tests/tone_oracle.rs`, unchanged here).
- `tests/support/tone_map_sweep.rs`, reused for AC6, AC7 and AC8.

## Expected Deliverables

- Every failing test in SPEC-128's `## Failing Tests` passes. The moved assertions are edited
  as listed there, and no other existing expected value changes (AC9).
- The two public functions, the private quantiser, the `Error` variant with its `Display` and
  `kind` rows, the rustdoc contract (AC10), the module-doc and `TONE_MAP_VERSION` doc moves,
  four determinism hashes recorded on arm64, the determinism and provenance doc rows, and the
  CHANGELOG entry.
- A PR against `main` from branch `feat/spec-128-srgb-f32-encoders`. Its description lists
  this handoff, the spec, the stage, the project, `DEC-105` and the decisions above, "new
  DEC: none (DEC-105 was proposed at design)", the provenance row, and the oracle layer with
  its red-proof counts.
- The gates, run and named in the handback:
  - `just test` (never `just test --all-features`; the recipe already passes it);
  - `just lint`, `just lint-ci`, `just lint-no-allow`, `just fmt-check`;
  - `just doc-check`, plus stable 1.101 `cargo doc` with `-D warnings`. CI's rustdoc is
    newer than the local nightly `doc-check` uses: PR 523 went red on CI over an ambiguous
    intra-doc link that `doc-check` passed;
  - `just wasm-check`, `just msrv`, `just validate`;
  - `just semver-check-offline 0.3.1 patch` if that baseline is cached. If it is not, say so
    and do not download it.

## Out of Scope

- Hable (`SPEC-127`) and its follow-ups `SPEC-101/FU-2` and `FU-3`. That includes the source
  scan's path forms: leave the scan's token list alone.
- A public quantiser, or an in-place or fused tone-map-and-encode entry (`DEC-105` open
  questions).
- Any change to an existing `tone` function, the committed tables, `tests/tone_oracle.rs`,
  `tone_map_f32_into`, `develop_into`, any existing determinism hash or `DEC-018`.
- Threading, SIMD or a fuzz target.
- Renaming "SPEC-102" in the brief, the stage or SPEC-101.
- `PROJ-007`'s files and the open review PR 507.

## Watch-outs (read before the first edit)

- Write the tests first, against stubs that compile but are wrong: for example, return
  `Ok(())` and write nothing, and make the quantiser return 0. Run them, keep the red output
  for the handback, and commit them alone before implementing.
- Write rule 2 in exactly the given order. Use `x <= 0.0` and `x >= 1.0`; NaN is refused
  before the loop. Scan with `src.iter().position(|v| !v.is_finite())` before any write, and
  write with a `zip`.
- The red-proof test asserts the exact mutant counts on the boundary sweep: truncation
  98,303, `· 65536` 98,812 and `f32` 32,768, out of 196,605 points. Build the boundary sweep
  exactly as AC4 writes it, or the counts move. If a count still differs, report it as a
  finding. Do not edit the spec's number.
- M4 (negatives not clamped) cannot fail, because Rust's `as` saturates. The spec says so. Do
  not invent a test for it.
- Record the determinism constants once, on this arm64 Mac. The x86_64 CI leg checks them.
  Say so in the handback. A disagreement on CI is a finding, not a re-record.
- Measure any number you write into a doc. The rustdoc states no GPU tolerance
  (`SPEC-101/FU-1`).
- Commit message bodies must be plain prose, with no code tokens such as attribute syntax,
  arrows or double-dash flags, or the push is rejected. Reword rather than retry. Use
  `/usr/bin/git`, not `rtk git`, and stage explicit paths.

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
