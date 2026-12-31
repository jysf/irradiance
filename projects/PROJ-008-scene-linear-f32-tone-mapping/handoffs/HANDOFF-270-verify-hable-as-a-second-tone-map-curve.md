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
  id: HANDOFF-270
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-30
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-127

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

# HANDOFF-270: Verify SPEC-127, Hable as a second tone-map curve

## Delegation Summary

The SPEC-127 orchestrating session (acting as `architect`) hands `SPEC-127` to a cold
`claude-opus-5` session (acting as `verifier`) for the **verify** cycle. The build merged in PR
536 (branch `feat/spec-127-hable`, squash commit `55b89cd` on `main`), and its handback is in
HANDOFF-268. The verify is independent and non-negotiable (`DEC-003`). Re-derive every check
from the spec, `DEC-107` and the code on `main`. Do not take the builder's report as evidence.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-127-hable-as-a-second-tone-map-curve.md`
  (the rule, the design probe, AC1 to AC13, the rule-clause map, mutants H1 to H10, the moved
  assertions, the provenance row)
- **Decision:** `./decisions/DEC-107-hable-is-the-uncharted-2-operator-normalised-at-the-white-point-in-a-cancellation-free-form-with-no-built-in-bias.md`
  (proposed; the ship accepts it)
- **Build handback:** HANDOFF-268. Read it last, after you have formed your own view.
- **Verify prompt:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/prompts/SPEC-127-verify.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 15, "During
  verify".
- **Source, if you want it:** John Hable, "Filmic Tonemapping Operators", filmicworlds.com,
  5 May 2010. Read the formula and constants only.

### Decisions that apply

`DEC-107`, `DEC-089` (the entry, options, refusals, all shared), `DEC-105` (the encoders,
untouched), `DEC-033`, `DEC-009` (negative control), `DEC-021` (the in-process oracle
red-proof shape).

### Constraints that apply

`oracle-must-be-shown-red`, `test-before-implementation`, `no-panics-on-untrusted-input`,
`provenance-recorded-per-algorithm`, `no-new-top-level-deps-without-decision`,
`one-spec-per-pr`, `library-not-application`.

## Expected Deliverables

- A verdict on the SPEC-127 build, with findings labelled `SB-N` (ship-blocking) or `FU-N`
  (follow-up), numbered from 1, written into this handoff's `## Handback`.
- The handback block filled with a real `tokens_total`, then `just handback-sync SPEC-127`.
- A verify PR against `main` from branch `verify/spec-127-hable`. It holds only this handoff,
  the spec's verify cost fields and the timeline. Leave the build's code and tests unchanged.

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold. Attack at least the
following.

1. **The algebra and the constants.** Derive for yourself that the post's
   `((t(At+CB)+DE)/(t(At+B)+DF)) − E/F`, with A 0.15, B 0.50, C 0.10, D 0.20, E 0.02, F 0.30,
   equals `t(42t+5)/(t(45t+150)+18)` exactly (not up to a scale), and that it is strictly
   increasing for `t ≥ 0`. Check `src/tone.rs` writes `h` and the rule in exactly `DEC-107`'s
   order, in `f64`, with `h(w)` computed once and the same `f64` as per sample.
2. **The probe's claims, independently.** In a scratch release crate outside the worktree, run
   the rule over every non-negative finite `f32` (2,139,095,040 inputs; about 30 s at nine
   option sets on 16 threads) against your own independent form. Confirm: 0 decreasing steps,
   0 outputs outside `[0, 1]`, at most 1 ulp from your form, and 0 differences when every
   `a·b + c` is contracted to `mul_add`, at least at (1, 11.2), (1, 4), (1, 2⁻²⁴), (1, 2²⁴) and
   (2²⁴, 11.2). Confirm the AC1 and AC3 anchor bits. Confirm the literal form's claimed
   failure below about 6.0e-10 (the build did not re-measure it).
3. **The oracle and its red-proof.** Is `tests/tone_map_oracle.rs`'s Hable form written from
   the post's symbols and not copied from `src/tone.rs`? Run the red-proof and confirm AC4's
   eleven exact counts. Apply H1, H2, H4, H5, H6, H8 and H9 to a **scratch copy** of the
   library (never the worktree) and confirm the shipped tests go red there, not only
   in-process.
4. **The source scan (`SPEC-101/FU-3`).** Read the new `banned_calls_in` and `has_path_call`.
   In a scratch copy, plant `f64::mul_add(`, `f64::powf(` and `.map(f64::sqrt)` in the
   shipped part of `src/tone.rs` and confirm `no_transcendental_on_the_encode_path` goes red
   for each. Look for a form it still misses that a plausible edit could use, and for a false
   positive on code `src/tone.rs` could reasonably contain.
5. **The hashes and FU-2's closure** (AC10). Confirm the three constants were recorded once on
   arm64, that the x86_64 CI leg passed on `55b89cd` (`gh run list --branch main`), and that
   `TONE_MAP_COMMITTED`, `SRGB_F32_ENCODE_COMMITTED` and every other existing constant are
   unchanged. Run the red-proofs. Is FU-2's `assert_eq!` (the `l / w / w` reorder reproduces
   the non-dyadic hash) a sound closure, or does it hide something?
6. **Nothing else moves** (AC12) and the contract (AC13). Reinhard's arm, `Default`, the
   encoders, the tables, `TONE_MAP_VERSION` and `[dependencies]` are unchanged. Read the
   `Hable` rustdoc and `tone_map_f32_into`'s rustdoc themselves, not only the tests: does
   either state a number it did not measure, or a GPU tolerance? Check the provenance row's
   class and wording (class 2, published description) and the CHANGELOG entry.
7. **The build's noted deviations.** `hable_default_white_point_is_11_2` was green against the
   stub (the design's stub already had the variant): does anything else in the suite really
   pin the 11.2 default? The rustdoc gives the `1e-30` example but not the 6.0e-10
   threshold. The build branch also merged `main` (a `CHANGELOG.md` conflict with SPEC-129):
   check the CHANGELOG reads correctly.

Mutants must be crash-safe: copy the crate to a scratch directory, mutate there, run there,
and delete it. Never leave a mutant in the worktree. At the end, `git status` must show no
`src/` or `tests/` changes.

Output exactly ONE of: APPROVED (at commit SHA) / PUNCH LIST / REJECTED.

## Out of Scope

- Fixing anything you find: report a finding, don't fix it.
- Merging, tagging or publishing.
- `SPEC-129` (lens correction warp) and its files, and the open PRs 535 and 537.
- Tunable Hable constants: jysf has asked for that to be framed as a new spec at SPEC-127's
  ship. It is not a finding against this build.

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
