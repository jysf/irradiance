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
  id: HANDOFF-266
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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

# HANDOFF-266: Verify SPEC-128, sRGB16 and sRGB8 encoders for display-linear f32

## Delegation Summary

The STAGE-039 orchestrating session (acting as `architect`) hands `SPEC-128` to a cold
`claude-opus-5` session (acting as `verifier`) for the **verify** cycle. The build merged in PR
528 (branch `feat/spec-128-srgb-f32-encoders`, merge commit `22f9f18` on `main`), and its
handback is in HANDOFF-265. The verify is independent and non-negotiable (`DEC-003`).
Re-derive every check from the spec, `DEC-105` and the code on `main`. Do not take the
builder's report as evidence.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-128-srgb16-and-srgb8-encoders-for-display-linear-f32.md`
  (the rule, the design probe, AC1 to AC10, the rule-clause map, mutants M1 to M10)
- **Decision:** `./decisions/DEC-105-the-display-linear-f32-srgb-encoders-quantise-to-u16-round-half-up-in-f64-clamp-to-0-1-and-refuse-non-finite-input.md`
  (proposed; the ship accepts it)
- **Build handback:** HANDOFF-265. Read it last, after you have formed your own view.
- **Verify prompt:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/prompts/SPEC-128-verify.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 15, "During
  verify".

### Decisions that apply

`DEC-105`, `DEC-018`, `DEC-025`, `DEC-089`, `DEC-009` (negative control), `DEC-021` (the
in-process oracle red-proof shape), `DEC-051` (wildcard-free `kind`), `DEC-016`.

### Constraints that apply

`oracle-must-be-shown-red`, `test-before-implementation`, `no-panics-on-untrusted-input`,
`provenance-recorded-per-algorithm`, `no-new-top-level-deps-without-decision`,
`one-spec-per-pr`, `library-not-application`.

## Expected Deliverables

- A verdict on the SPEC-128 build, with findings labelled `SB-N` (ship-blocking) or `FU-N`
  (follow-up), numbered from 1, written into this handoff's `## Handback`.
- The handback block filled with a real `tokens_total`, then `just handback-sync SPEC-128`.
- A verify PR against `main` from branch `verify/spec-128-srgb-f32-encoders`. It holds only
  this handoff, the spec's verify cost fields and the timeline. Leave the build's code and
  tests unchanged.

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold. Attack at least the
following.

1. **The quantiser's exactness claim.** Independently of the spec's probe, re-run rule 2
   over every `f32` bit pattern in `[0, 1]` (1,065,353,217 inputs, a few seconds in a release
   build in scratch). Compare it with your own integer round-half-up oracle written from the
   bits. Confirm 0 differences, that `x = 0.5` is the only tie, and the AC1 anchors. Then
   check the FMA argument: is `f64::from(x) * 65535.0` really exact for every `f32` in range,
   and does `f64::mul_add(x, 65535.0, 0.5)` give the same `q` everywhere?
2. **The oracle and its red-proof.** Run the red-proof in `tests/srgb_f32_encode.rs` and the
   `src/tone.rs` unit tests, and confirm the pre-registered counts (98,303, 98,812 and
   32,768 on 196,605 points). Is the test's oracle written from `DEC-105`'s text, and not
   copied from `src/tone.rs`? Apply M1, M2 and M3 to a **scratch copy** of the library
   (never the worktree) and confirm the tests go red there too, not only in-process.
3. **The refusal order and the dst-untouched rule** (rule 1, AC5). Apply M5 (NaN encoded as
   0), M6 (last bad index), M7 (write as you go) and M8 (non-finite checked before length)
   to a scratch copy, for both encoders. Each must go red.
4. **The 8-bit path.** Confirm `encode_srgb8_from_f32_into` goes through the 16-bit `q`.
   Apply M9 (a direct 8-bit quantise) in scratch and confirm AC2's 8-bit half goes red.
5. **The determinism hashes** (AC7). Confirm the four constants were recorded once on arm64,
   that the x86_64 CI leg passed on `22f9f18` (`gh run list --branch main`), and that no
   existing hash constant changed. Run the red-proof, and apply M10 (state across samples)
   in scratch to see the slice tests move.
6. **AC9 and AC10.** Check AC9 (nothing else moves: tables, `tests/tone_oracle.rs`, the
   existing encoders, `tone_map_f32_into`, the source scan's token list, `[dependencies]`).
   For AC10, read the rustdoc itself, not only the test: does it state anything numeric it
   did not measure? Also check the provenance row's class and the CHANGELOG entry.
7. **The builder's deviation.** AC8's slice test on input (a) moved to `tests/determinism.rs`
   as `srgb_f32_encode_is_slice_invariant_on_the_hash_input`. Is it equivalent to what AC8
   asks? Also check the no-panic sweep fix noted in commit `4136c33`.

Mutants must be crash-safe: copy the crate to a scratch directory, mutate there, run there,
and delete it. Never leave a mutant in the worktree. At the end, `git status` must show no
`src/` or `tests/` changes.

Output exactly ONE of: APPROVED (at commit SHA) / PUNCH LIST / REJECTED.

## Out of Scope

- Fixing anything you find: report a finding, don't fix it.
- Merging, tagging or publishing.
- Touching PROJ-007 files.
- `SPEC-127` (Hable) and `SPEC-101/FU-2`, `FU-3`.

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
