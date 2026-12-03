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
  id: HANDOFF-239
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-03
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: PATCH-005

project:
  id: PROJ-006
  stage: STAGE-XXX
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

# HANDOFF-239: the package check inspects the archive it built

## Delegation Summary

`claude-opus-5` (acting as `architect`) hands `PATCH-005` to `claude-opus-5`
(acting as `verifier`) for the **`verify`** cycle. You did not write this patch.
Review it cold.

## Context the Receiving Agent Needs

### Primary

- **Patch:** `./projects/PROJ-006-spectral-monochrome-mixer/patches/PATCH-005-the-package-check-inspects-the-archive-it-built.md`
- **Stage (finding 5):** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-042-decoder-correctness-from-the-7f0b584-review.md`
- **The check:** `./scripts/package-targets-check.sh`
- **The new red-proof:** `./scripts/package-targets-check-red-proof.sh`
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **Patch lane:** AGENTS.md "The patch lane" and `docs/decisions/DEC-003-patch-lane.md`

### Decisions that apply

- `decisions/DEC-048` — the `irr` binary is gated behind the `irr` feature; this
  check is what keeps it gated. Not changed by this patch.
- `decisions/DEC-009` (red-proof needs a negative control) — the red-proof's
  scenario 1 is the control; scenarios 2 and 3 are the faults.

### Constraints that apply

- `oracle-must-be-shown-red` — the red-proof was run red on main before the fix.
- `library-not-application` — unchanged; the check still enforces it.

### Prior related work

- SPEC-055 — wrote the check (PR history in `git log -- scripts/package-targets-check.sh`).

## What it does

The check ran `cargo package` and then read the archive from a hard-coded
`$ROOT/target/package/<name>-<version>.crate`. Cargo writes it under the target
dir it was given, so with `CARGO_TARGET_DIR` elsewhere the check reported a
missing archive, or inspected a stale archive of the same version. The fix passes
`--target-dir "$TMP/package-target"` to `cargo package` and reads the archive
from there. Steps 1, 3 and 4 (default build, positive control, deliberate fault)
are unchanged.

## What to attack

1. **Red on main, green after, by yourself.** Check out `origin/main`'s
   `scripts/package-targets-check.sh` into a disposable clone that has this
   branch's red-proof, run the red-proof, and see all three scenarios red; then
   run it on the branch head and see it green.
2. **Does the red-proof test the check it claims to?** It copies the check into
   each temp crate so the check's `$ROOT` is the copy. Confirm a mutation of the
   real check (for example, putting the hard-coded path back) turns the red-proof
   red, and that the red-proof never writes to the working tree.
3. **Scenario 3 asserts a failure at the packaged build** by grepping for
   `cargo build … failed`. Could it pass for the wrong reason (for example, the
   copy's default build in step 1 failing instead)? Step 1 builds the copy's full
   `src/`, so it should not; confirm.
4. **Other places a target dir leaks.** `build.target-dir` in a cargo config,
   `CARGO_BUILD_TARGET_DIR`, or a `.cargo/config.toml` in the repo: does
   `--target-dir` beat each of them for `cargo package`?
5. **Callers:** `just package-targets-check`, CI job `package-surface`, the new CI
   job `package-surface-red-proof` and `just package-targets-check-red-proof`.
   Observe CI green on the SHA you approve.
6. **The folded-in fix:** `guidance/signals.yaml` line 287 reads
   `legally-RATIONAL` again (separate commit). Confirm 20c99f5 corrupted no other
   line.

## Out of Scope

- Finding 6 (reshaped JPEG frames) and anything under `src/`.
- PROJ-007 and PROJ-008 files.
- CHANGELOG and archiving: the ship cycle's job.
- Merging, `handback-sync`.

## Return Criteria — how to hand back

1. Gates you ran, pasted: at least `just package-targets-check`,
   `just package-targets-check-red-proof`, `just validate`, `just cost-audit`,
   `just gate-audit`, and `just test` (bare; it already has all features) with the
   corpus set.
2. Red-on-main reproduced (all three scenarios) and green on the branch head.
3. Mutate in a disposable clone and use `/usr/bin/git` for anything you report.
4. Fill the `handback:` front-matter with a real `tokens_total` measured from your
   transcript (each `message.id` once), and correct `handoff.to_agent` to the
   model that ran. `notes:` on one physical line.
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
