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
  id: HANDOFF-257
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5         # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-08
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: PATCH-009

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

# HANDOFF-257: post-0.3.0 tooling and test signals

## Delegation Summary

`claude-opus-5` (acting as `architect`) hands `PATCH-009` to `claude-opus-5-5`
(acting as `verifier`) for the **`verify`** cycle. You did not write this patch.
Review it cold.

## Context the Receiving Agent Needs

### Primary

- **Patch:** `./projects/PROJ-006-spectral-monochrome-mixer/patches/PATCH-009-post-0-3-0-tooling-and-test-signals.md`
  (Problem, Fix, Failing Tests and the red/green evidence per item, V-2 to V-7).
- **Signals:** `semver-check-release-type-on-a-0x-minor-bump`, `packaged-lock-pins-yanked-serde`,
  `ignored-cargo-lock-breaks-a-fresh-offline-semver-check`, `readme-examples-compiled-nowhere`,
  `develop-version-9-doc-omits-colour-bad-pixel-change` and
  `no-alloc-test-for-the-developed-mix-scratch-develop` in `guidance/signals.yaml`. They came
  from the SPEC-125 cold verify (HANDOFF-256, its V-2 to V-7).
- **Precedent:** `./projects/PROJ-006-spectral-monochrome-mixer/patches/done/PATCH-008-*.md`
  and its verify, HANDOFF-254.
- **Patch lane:** AGENTS.md "The patch lane" and the handoff/handback contract.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `DEC-009` — a red-proof runs a control green, then a mutation red.
- `DEC-028` — `DEVELOP_VERSION` is the develop's output epoch; this patch adds a doc
  sentence and leaves it at "9".
- `DEC-060` — the scratch develop allocates nothing; V-7 adds a count.
- `DEC-086` — the colour path's `FixBadPixelsConstant`, the change V-6 documents.

### Constraints that apply

- `oracle-must-be-shown-red` — every new check ships with its red.
- `no-new-top-level-deps-without-decision` — V-5 adds no dependency.
- `cost-captured-per-cycle` — the handback below.

## What it does

1. **V-2.** `just semver-check-offline baseline="0.2.7" release_type="minor"` passes
   `--release-type`, refuses `major` and anything but `minor` or `patch`, and fails a run
   whose summary reports 0 checks.
2. **V-4.** The same recipe refuses up front when there is no `Cargo.lock` (naming the main
   checkout's lock to copy in, when it finds one), before cargo writes a lock, and runs
   `cargo fetch --offline` first so a lock naming an uncached package fails with a clear line.
3. **V-3.** A release-runbook line (release-spec template Phase 2, and AGENTS.md "Publishing
   is the maintainer's"): publish from a fresh worktree of the tagged SHA, or `cargo update`
   first, and `cargo package` must print no `yanked` warning. No committed lock.
4. **V-5.** `tests/readme_examples.rs`: the eight README `rust` blocks, copied verbatim into
   functions that compile and are never called, and a test that each README block appears
   there line for line (whitespace-trimmed). No change to README.md, src or the rendered docs.
5. **V-6.** One paragraph in `DEVELOP_VERSION`'s rustdoc ("9") for SPEC-098's colour
   bad-photosite and malformed-optional-opcode changes.
6. **V-7.** `the_developed_mix_allocates_nothing_on_the_cc0_leica_colour_files` in
   `tests/develop_scratch_alloc.rs` (tier B: the CC0 M10 and Q2).

## What to attack

1. **V-2.** Does `minor` match the project's policy for a 0.x minor bump (no breaking change)?
   Reproduce: origin/main's recipe on the 0.3.0 tree reports 0 checks and exits 0; the
   branch's runs 202 checks both ways. Is the 0-checks grep robust to the tool's output
   (colour codes, a future format)? Would `patch` be the better default for a 0.3.x patch?
2. **V-4.** On a tree with no `Cargo.lock` (a fresh worktree has none), the branch's recipe
   exits 1 and writes no lock; origin/main's fails with an HTTP-request error and leaves a
   lock behind. Does `cargo fetch --offline` ever touch the network or rewrite a full lock?
3. **V-3.** Is a runbook line enough, or does the signal's analysis argue for a committed
   lock? The packages are dev-dependencies (via `toml`); a library consumer never resolves
   them; the lock ships only for `cargo install --features irr`.
4. **V-5.** Do the copies really match the README (break one README line in a scratch copy)?
   Would a block that only differs in whitespace inside a line slip through? Are all eight
   blocks compiled under `--all-features` (the `write` block is `cfg(feature = "write")`)?
   Is anything in the fragments' parameter types papering over a README error?
5. **V-6.** Is the sentence accurate against the CHANGELOG's SPEC-098 release correction?
6. **V-7.** Does the test run, not skip, with the corpus (the Q2 carries `OpcodeList1`;
   the M10 does not)? Red with an allocation planted where the colour path resolves a
   `FixBadPixelsConstant`, in a scratch copy only. Is it in `just test`'s debug re-run?
7. **No output or API change.** `DEVELOP_VERSION` "9", `MONO_MIX_VERSION` "1", no
   `Cargo.toml` change, the only `src/` change a doc comment.

## Out of Scope

- The ship (CHANGELOG, signal status changes, archive). Merging, tagging, publishing.
- `colour-develop-could-skip-a-malformed-optional-opcode` (a behaviour change, left for the
  PROJ-006 code review).
- Raising the recipe's default baseline to 0.3.0 (not in the local cache; fetching it is the
  maintainer's call).
- Anything under PROJ-007 or PROJ-008.

## Return Criteria — how to hand back

1. Gates you ran, pasted: at least `just validate`, `just cost-audit`, `just gate-audit`,
   `just pb-guard`, `just lint-ci`, `just fmt-check`, `just doc-check`,
   `just semver-check-offline` (never the fetching `just semver-check`), and `just test`
   (bare; it already has all features) with `IRRADIANCE_CORPUS_DIR` set.
2. Red before reproduced and green on the branch head, for each item that has a red.
3. Mutate only in disposable copies; use `/usr/bin/git` for anything you report. No
   download, no network `cargo update`. Never commit or quote a value from the local pin
   file.
4. Fill the `handback:` front-matter with a real `tokens_total` measured from your
   transcript (each `message.id` once), priced per `docs/cost-tracking.md` "Pricing", and
   correct `handoff.to_agent` to the model that ran. `notes:` on one physical line.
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
