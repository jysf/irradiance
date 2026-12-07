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
  id: HANDOFF-249
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-07
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: PATCH-007

project:
  id: PROJ-006
  # No `stage:` — a patch attaches to the PROJECT, not a stage (projects/_templates/patch.md).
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

# HANDOFF-249: private doc links and hygiene residuals before 0.3.0

## Delegation Summary

`claude-opus-5` (acting as `architect`) hands `PATCH-007` to `claude-opus-5`
(acting as `verifier`) for the **`verify`** cycle. You did not write this patch.
Review it cold.

## Context the Receiving Agent Needs

### Primary

- **Patch:** `./projects/PROJ-006-spectral-monochrome-mixer/patches/PATCH-007-private-doc-links-and-hygiene-residuals-before-0-3-0.md`
  (Problem, Fix, Failing Tests and the red/green evidence per item).
- **The patch it follows:** `./projects/PROJ-006-spectral-monochrome-mixer/patches/done/PATCH-006-pre-release-hygiene-before-0-3-0.md`,
  its Follow-ups table (V-3, V-4, V-6 and item 7 are this patch's scope; V-5 is not).
- **Signals:** `ljpeg-private-doc-links-break-the-private-items-doc-build`,
  `handback-sync-does-not-take-a-patch`, `spec-cost-totals-not-checked-against-sessions`,
  `fuzz-ac-does-not-reach-the-new-entries` in `guidance/signals.yaml`.
- **Patch lane:** AGENTS.md "The patch lane" and the handoff/handback contract.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `decisions/DEC-003` — the patch lane: no new product command or flag, no pixel change.
- `decisions/DEC-009` — a gate's red-proof runs a control green, then a mutation red.
- `decisions/DEC-013` — the delegated-cost handback contract `handback-sync` serves.

### Constraints that apply

- `oracle-must-be-shown-red` — each item was shown red before its fix.
- `no-panics-on-untrusted-input` — the new seeds take the develop and demosaic fuzz
  smoke jobs into the developed mix.
- `cost-captured-per-cycle` — cost-audit's session_count check.

## What it does

1. **Doc links.** 26 unresolved intra-doc links in the private-items doc build, fixed
   in doc comments: the outer doc on `mod ljpeg;` (lib.rs) becomes a plain comment (it
   merged with the module's inner docs, which rustdoc then resolved from the crate
   root: 14 links), and 12 links to `cfg(test)`-only items in `color.rs`, `warp.rs`
   and `demosaic.rs` now point at the production items or name the test item as code.
   `scripts/doc-check.sh` (the `docs` CI job and `just doc-check`) also builds both
   feature surfaces with `--document-private-items`, after the public builds;
   `scripts/doc-check-red-proof.sh` plants one broken private link.
2. **V-4.** `scripts/handback-sync.sh` refuses an id that is not SPEC or PATCH plus
   digits; `scripts/handback-sync-red-proof.sh` scenario 5.
3. **V-6.** `cost_totals_mismatch` (`scripts/_lib.sh`) compares `session_count` with the
   number of session entries; three cases in `scripts/cost-audit-red-proof.sh`.
4. **V-3.** A synthetic colour-calibrated CFA seed (`examples/fuzz-seeds.rs`
   `colour_mix_seed`): `fuzz/seeds/demosaic/colour-cfa-calibrated.tiff` and two
   develop seeds with option bit 6. No target change.

## What to attack

1. **Red before, green after, by yourself.** In a disposable copy: main's
   `doc-check.sh` with the new red-proof (red: "did NOT go red on a private doc");
   main's `handback-sync.sh` with the new red-proof; main's `_lib.sh` with the new
   cost-audit red-proof. Then each on the branch head.
2. **The doc fixes say true things.** Read each of the 26 rewordings against the code:
   does each linked item exist outside tests, and is each sentence still accurate?
   Is anything in the public docs changed (it should not be)?
3. **The gate's shape.** Is the private build in the same script, job and recipe, and
   does a public doc linking a private item still fail by `private_intra_doc_links`
   (the private builds turn that lint off, so they must run after)?
4. **handback-sync.** Other bad ids (`SPIKE-001`, `spec-007`, an empty string,
   `PATCH-007 extra`): clean refusal, nothing written?
5. **cost-audit.** Every shipped spec and patch still passes; a missing
   `session_count` line, and a count that is right but written `"3"`.
6. **V-3.** On a scratch copy with a panic at the top of `developed_mix_strips`, run each
   CI fuzz command (`cargo +nightly fuzz run <t> fuzz/corpus/<t> fuzz/seeds/<t> --
   -max_total_time=60`, empty corpus) with main's seeds and with the branch's: survives
   then found. And the unplanted tree runs 60 s clean. Does the seed reach the CA arm
   (`MixCa`) or only the plain strips? (It has no CA warp; say whether that matters.)
7. **No output change.** `DEVELOP_VERSION` and `MONO_MIX_VERSION` unchanged, no `src/`
   edit outside doc comments, digest tests and the corpus suite unchanged.

## Out of Scope

- PATCH-006/V-5 (the 62-round bound; its signal note stays as it is), the perf AC
  wording, anything under PROJ-007 or PROJ-008.
- CHANGELOG and archiving: the ship cycle's job. Merging.

## Return Criteria — how to hand back

1. Gates you ran, pasted: at least `just validate`, `just cost-audit`,
   `just cost-audit-red-proof`, `just handback-sync-red-proof`, `just doc-check`,
   `just doc-check-red-proof`, `just gate-audit`, `just lint-ci`, and `just test`
   (bare; it already has all features) with `IRRADIANCE_CORPUS_DIR` set.
2. Red before reproduced and green on the branch head.
3. Mutate only in disposable copies; use `/usr/bin/git` for anything you report.
4. Fill the `handback:` front-matter with a real `tokens_total` measured from your
   transcript (each `message.id` once), priced per `docs/cost-tracking.md`
   "Pricing", and correct `handoff.to_agent` to the model that ran. `notes:` on
   one physical line.
5. Verdict: ✅ APPROVED (with SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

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
