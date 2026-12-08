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
  id: HANDOFF-255
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-08
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-125

project:
  id: PROJ-006
  stage: STAGE-044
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

# HANDOFF-255: irradiance 0.3.0 release: the spectral monochrome mixer

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-125` to a fresh `claude-opus-5-5`
session (acting as implementer) for the **build** cycle: Phase 1 of the 0.3.0 release, the
reversible prep PR. You never tag, publish or download, and you never run `cargo publish`.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-125-irradiance-0-3-0-release-the-spectral-monochrome-mixer.md`.
  Its "Build work" list, steps 1 to 11 in order, is your task list. Its "Design probes"
  are what you re-run on your candidate and compare.
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-044-the-0-3-0-release-the-spectral-monochrome-mixer.md`
  (the maintainer's answers to Open Questions 1 to 5, the success criteria, the licence
  findings and the risks).
- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`.
- **The model to copy:** `./projects/PROJ-005-public-dng-writer-for-the-onyx-darkroom/specs/done/SPEC-095-irradiance-0-2-7-release-the-public-dng-writer.md`
  (0.2.7: the Release Notes shape, the internal record, the packaged-crate check and the
  filled Release Pre-Flight). Also SPEC-083 (0.2.4) and SPEC-090 (0.2.6) under
  `projects/*/specs/done/`.
- **PATCH-008:** `./projects/PROJ-006-spectral-monochrome-mixer/patches/done/` (the local
  pin file, `just pb-guard`, `just semver-check-offline`).
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `DEC-006` (`docs/decisions/`): the two-phase release and the pre-flight categories.
- `DEC-028`: irradiance publishes to crates.io, honestly scoped.
- `DEC-096`: `DEVELOP_VERSION` `"9"`, STAGE-042's one bump.
- `DEC-100`: the reshaped-tile refusal. `DEC-101`: the mono develop's exact, smaller
  scratch (SPEC-120). `DEC-102`: the threaded develop and `scratch_len_threaded`.
- `DEC-083`, `DEC-084`: the mixer's weights and the developed mix. `DEC-103`: the five
  presets are frozen once published.

### Constraints that apply

- `library-not-application`: no binary ships; `irr` stays behind its dev feature.
- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty.
- `license-policy`: nothing derived from the -PB files is committed, packaged or quoted.

### Prior related work

- PR 345 / HANDOFF-197 / SPEC-095: the 0.2.7 prep.
- PRs 490, 491, 493, 494: PATCH-008, which cleared the tree the package check reads.
- PR 489: the STAGE-044 frame.

### Environment

- `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images` (the corpus and
  the local pin file `irradiance-local-pins.toml`).
- `IRRADIANCE_DNG_VALIDATE=~/PSeven/experiments/crustimg_redo_plus/tools/dng_sdk/build/dng_validate`
  (local only; never vendored or in CI).
- `just test` bare (it already passes `--all-features`), in the background with one
  blocking wait; nothing heavy beside it.
- `/usr/bin/git`, not `rtk git`, to establish branch and HEAD.
- `wasm32-unknown-unknown` is installed; the cached 0.2.7 is at
  `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/irradiance-0.2.7/`.

## Expected Deliverables

- Branch `release/0.3.0-prep`, cut from an up-to-date `origin/main` after the SPEC-125
  design PR merges, past step 1's PROJ-007 guard. **If any `src/` or `Cargo.toml` commit
  since `v0.2.7` is not PROJ-006's, stop with `[?]` and report; do not re-scope.**
- One PR against `main` carrying only: `Cargo.toml` (the version line), `CHANGELOG.md`
  (the promotion and corrections), README wording, and this project's records (the spec's
  Release Notes, internal record and Pre-Flight; the timeline; this handoff's handback).
- The spec's `## Release Notes` and internal record written, the Pre-Flight filled
  `[now]` / `[cut]` / `N/A`, and every gate in step 11 green.
- The packaged-crate lanes (step 6) and the -PB check on the package (step 7) recorded:
  commands, exit codes, the consumer's CC0 digests, pb-guard counts.
- PR description referencing HANDOFF-255, SPEC-125, STAGE-044, PROJ-006 and the decisions
  above.

## Out of Scope

- Any change to `src/`, `tests/`, `examples/`, fuzz targets or any output bit.
  `DEVELOP_VERSION` stays `"9"`, `MONO_MIX_VERSION` `"1"`. A defect found in prep goes in
  the handback.
- Any `Cargo.toml` line besides the version; the seal batch.
- Tagging, `cargo publish` (dry run included), a GitHub release, any download.
- PROJ-007 and PROJ-008 files; SPEC-122 F-1 to F-3; negative weights.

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
