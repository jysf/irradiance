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
  id: HANDOFF-248
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-07
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: PATCH-006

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

# HANDOFF-248: pre-release hygiene before 0.3.0

## Delegation Summary

`claude-opus-5` (acting as `architect`) hands `PATCH-006` to `claude-opus-5`
(acting as `verifier`) for the **`verify`** cycle. You did not write this patch.
Review it cold.

## Context the Receiving Agent Needs

### Primary

- **Patch:** `./projects/PROJ-006-spectral-monochrome-mixer/patches/PATCH-006-pre-release-hygiene-before-0-3-0.md`
  (Problem, Fix, Failing Tests and the red-proof evidence per item).
- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md` (the
  Next line names this patch).
- **Signals:** `handback-sync-does-not-take-a-patch`,
  `fuzz-targets-without-a-ci-smoke-job`, `spec-cost-totals-not-checked-against-sessions`,
  `worktree-path-length-biases-a-cross-binary-timing`,
  `ljpeg-private-doc-links-break-the-private-items-doc-build` in `guidance/signals.yaml`.
- **SPEC-122 follow-ups F-1 to F-3:** the SPEC-122 verify's evidence is in the
  orchestrator's notes folder, `spec-122-verify-evidence.md`; the signal
  `worktree-path-length-biases-a-cross-binary-timing` quotes the start-path sweep.
- **Patch lane:** AGENTS.md "The patch lane" and the handoff/handback contract.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `decisions/DEC-091` — perf-bench's rounds. Item 7 (equal-length links) is
  amended by this patch: each round's link folder is padded by a different amount.
- `decisions/DEC-013` — the delegated-cost handback contract `handback-sync` serves.
- `decisions/DEC-003` — the patch lane: no new product command or flag, no
  pixel change.

### Constraints that apply

- `oracle-must-be-shown-red` — each red-proof was run red on main before the fix.
- `no-panics-on-untrusted-input` — the two new CI jobs fuzz it.
- `cost-captured-per-cycle` — cost-audit's new totals check.

## What it does

Six of the seven scoped items; the seventh (the private-items doc links) is
split off, see the patch's "Split off".

1. `scripts/handback-sync.sh` takes `PATCH-NNN`, finds a spec or patch already
   under `done/`, and reads the project directory from the path.
2. CI jobs `fuzz-develop` and `fuzz-demosaic` (60 s smoke, the shape of the
   others) and `just fuzz-demosaic`.
3. `scripts/cost-audit.sh` fails a shipped spec or patch whose `cost.totals` are
   not the sum of its sessions (tokens exactly, USD to the cent).
   `find_all_patches` and `find_all_specs` return success for a project without the
   folder; before, cost-audit's patch loop stopped at PROJ-002 and never audited
   PATCH-005.
4. `examples/perf-bench.rs` with `--against`: each child index starts from a link
   folder padded by `(17 * i) mod 64` characters.
5. `src/develop.rs`: a doc sentence only.
6. `fuzz/fuzz_targets/develop.rs`: the scratch-threaded refusal arm checks dst.

## What to attack

1. **Red on main, green after, by yourself.** Run the three red-proofs
   (`just handback-sync-red-proof`, `just cost-audit-red-proof`,
   `cargo test --test perf_bench patch006`) against main's scripts and support code
   in a disposable copy, then on the branch head.
2. **Do the red-proofs test what they claim?** Mutate the fixes in a disposable copy
   (the patch lists the mutants it ran); look for one that survives.
3. **cost-audit's reach.** Confirm every shipped spec and patch is now visited
   (PATCH-005 included) and that today's tree passes; try a session whose
   `estimated_usd` is null, a totals block with `tokens_total: null`, and an
   active patch at `cycle: ship`.
4. **handback-sync on a real tree.** `just handback-sync PATCH-005` on a copy:
   HANDOFF-239's session is already on the ledger, so it should only stamp
   `synced_at`. Does a `SPIKE-NNN` or a bad id still fail cleanly?
5. **The CI fuzz jobs** run and pass on this PR's CI, and fail on a planted crash
   (the patch shows a local run of each job's command on a scratch copy with a
   panic planted in the library).
6. **The padded links.** Read `link_both` and `Spawn::program`: do both binaries of
   a round share the folder, does a replacement get a padding no round used, is
   the folder removed after the run? If you can, run a rounds row against a copy
   of the same binary on a corpus body and read the per-child times.
7. **No output change.** `DEVELOP_VERSION` 9 and `MONO_MIX_VERSION` 1, the digest
   tests and the corpus suite unchanged.

## Out of Scope

- The private-items doc links (split off), the perf AC wording
  (`perf-rounds-ran-on-a-loaded-machine`), anything under PROJ-007 or PROJ-008.
- CHANGELOG and archiving: the ship cycle's job. Merging.

## Return Criteria — how to hand back

1. Gates you ran, pasted: at least `just validate`, `just cost-audit`,
   `just cost-audit-red-proof`, `just handback-sync-red-proof`, `just gate-audit`,
   `just lint-ci`, and `just test` (bare; it already has all features) with
   `IRRADIANCE_CORPUS_DIR` set.
2. Red on main reproduced and green on the branch head.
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
