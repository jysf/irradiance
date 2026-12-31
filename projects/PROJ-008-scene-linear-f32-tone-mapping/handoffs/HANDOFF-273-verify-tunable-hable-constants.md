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
  id: HANDOFF-273
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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

# HANDOFF-273: Verify SPEC-130, tunable Hable constants

## Delegation Summary

The SPEC-130 orchestrating session (acting as `architect`) hands `SPEC-130` to a cold
`claude-opus-5` session (acting as `verifier`) for the **verify** cycle. The build merged in PR
548 (branch `feat/spec-130-tunable-hable`, squash commit `80926d4` on `main`), and its handback
is in HANDOFF-272. The verify is independent and non-negotiable (`DEC-003`). Re-derive every
check from the spec, `DEC-108` and the code on `main`. Do not take the builder's report, or
the design probe's numbers, as evidence.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-130-tunable-hable-constants.md`
  (the rule, the design probe, AC1 to AC12, the oracle and mutants T1 to T8, the rule-clause
  map, the distinguishing fixtures, the moved assertions, the provenance draft)
- **Decision:** `./decisions/DEC-108-hable-constants-are-a-checked-option-in-a-general-form-with-an-exact-f-times-c.md`
  (proposed; the ship accepts it). `DEC-107` is the rule at the default constants.
- **Build handback:** HANDOFF-272. Read it last, after you have formed your own view.
- **Verify prompt:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/prompts/SPEC-130-verify.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 15, "During
  verify".

### Decisions that apply

`DEC-108`, `DEC-107`, `DEC-089` (the entry, options and refusal order, extended by one step),
`DEC-058`, `DEC-051` (the new variant's kind and the table's count), `DEC-033`, `DEC-009`
(negative control), `DEC-021` (the in-process oracle red-proof shape).

### Constraints that apply

`oracle-must-be-shown-red`, `test-before-implementation`, `no-panics-on-untrusted-input`,
`provenance-recorded-per-algorithm`, `no-new-top-level-deps-without-decision`,
`one-spec-per-pr`, `library-not-application`.

## Expected Deliverables

- A verdict on the SPEC-130 build, with findings labelled `SB-N` (ship-blocking) or `FU-N`
  (follow-up), numbered from 1, written into this handoff's `## Handback`.
- The handback block filled with a real `tokens_total`, then `just handback-sync SPEC-130`.
- A verify PR against `main` from branch `verify/spec-130-tunable-hable`. It holds only this
  handoff, the verify prompt, the spec's verify cost fields and the timeline. Leave the build's
  code and tests unchanged.

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold. Attack at least the
following.

1. **The algebra and the acceptance rule.** Derive for yourself that
   `g(t) = t(p·t + q) / (t(A·t + B) + DF)`, with `p = (F − E)A` and `q = (FC − E)B`, is `F`
   times the post's `((t(At+CB)+DE)/(t(At+B)+DF)) − E/F`, so the ratio `g(l)/g(w)` is the
   normalised curve. Derive the derivative's sign condition and check `DEC-108` §2's claim:
   under its ranges the curve is strictly increasing on every `t ≥ 0`, and both `C ≤ 1` and
   `E < F·C` are needed for that. Check the magnitude bound in the spec's probe section (no
   intermediate subnormal, zero or infinite for any accepted set, exposure, white point and
   input). Check that `src/tone.rs` writes the checks, `two_product` and `g` in exactly the
   spec's order, in `f64`.
2. **The probe's claims, independently.** In a scratch release crate outside the worktree,
   evaluate the curve more precisely than `f64` by a method of your own choosing (not a copy of
   the test's oracle), and run the library's rule over every non-negative finite `f32`
   (2,139,095,040 inputs) at several accepted constant sets of your own choosing, including
   range corners and a set with E just below `F·C`, at several exposure and white-point pairs.
   Confirm: 0 decreasing steps, 0 outputs outside `[0, 1]` or equal to `-0.0`, at most 1 ulp
   from your reference. Then check the probe's other claims: that a rounded `F·C` is badly off
   at E 2⁻⁴⁰ below `F·C`; that the general form at the default constants differs from the
   integer form on 1,247 inputs at (1, 11.2); and that `mul_add` contraction of `g` moves
   outputs at the GDC set. Try to find an accepted constant set that breaks any guarantee.
3. **The oracle and its red-proof.** Is `tests/tone_map_oracle.rs`'s double-double oracle
   written from the operator's symbols, not from `src/tone.rs`, and is it as precise as
   claimed? Run the red-proof and confirm AC4's exact counts. Apply T1, T2, T3, T5, T6 and T8
   (at least two of the six skipped fields) to a **scratch copy** of the library (never the
   worktree) and confirm the shipped tests go red there, not only in-process.
4. **The refusals.** Every range end inclusive or exclusive as the rule says; NaN, ±inf,
   `-0.0`; the joint test with the `f64` product; the order (own ranges A to F, then joint;
   after exposure and white point, before length and NaN); `dst` untouched on every refusal;
   no check under Reinhard. Look for a refused set that the rule accepts, or the reverse.
5. **The switch.** The default constants take `DEC-107`'s integer form and the code of that arm
   is unchanged from `main` before the build (`aaa4291`). Confirm AC1's two pinned inputs
   really separate the two forms. A set one `f64` ulp from the defaults takes the general form.
6. **The hashes.** Confirm `HABLE_TUNED_COMMITTED` was recorded once on arm64, that the x86_64
   CI leg passed on `80926d4` (`gh run list --branch main`), and that `HABLE_COMMITTED`,
   `TONE_MAP_COMMITTED`, `TONE_MAP_NON_DYADIC_COMMITTED`, `SRGB_F32_ENCODE_COMMITTED` and every
   other existing constant are unchanged. Run the red-proofs. The build dropped two of AC10's
   conditional rows (FMA, and the general form at the defaults, each changing 0 hash samples)
   and pinned each zero with an equality assert: is that sound, and does anything else pin
   those two clauses?
7. **Nothing else moves, and the contract.** Reinhard's arm, `ToneMapCurve`, the encoders, the
   tables, `TONE_MAP_VERSION` and `[dependencies]` are unchanged; `just semver-check-offline
   0.3.2 patch` passes. Read the `HableConstants`, `ToneMapOptions::hable` and
   `tone_map_f32_into` rustdoc themselves, not only the tests: does any state a number it did
   not measure, or a GPU tolerance? Check the `Error` variant's text and kind, the
   `tests/error_kind.rs` counts and the `DEC-051` sentence, the provenance addition (class 2,
   the Dekker citation) and the CHANGELOG entry.
8. **The build's noted deviations** (in HANDOFF-272, read last): AC4's "moved 2 ulps" row, the
   rustdoc test that skips attribute lines, and the two dropped rows. Are they findings?

Mutants must be crash-safe: copy the crate to a scratch directory, mutate there, run there,
and delete it. Never leave a mutant in the worktree. At the end, `git status` must show no
`src/` or `tests/` changes.

Output exactly ONE of: APPROVED (at commit SHA) / PUNCH LIST / REJECTED.

## Out of Scope

- Fixing anything you find: report a finding, don't fix it.
- Merging, tagging or publishing; release prep.
- `SPEC-102` (PROJ-007) and `src/dng/`, and the open PRs 544 and 546.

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
