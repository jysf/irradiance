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
  id: HANDOFF-254
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5         # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-08
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: PATCH-008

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

# HANDOFF-254: the -PB values move to a local pin file, and three tooling signals

## Delegation Summary

`claude-opus-5` (acting as `architect`) hands `PATCH-008` to `claude-opus-5-5`
(acting as `verifier`) for the **`verify`** cycle. You did not write this patch.
Review it cold.

## Context the Receiving Agent Needs

### Primary

- **Patch:** `./projects/PROJ-006-spectral-monochrome-mixer/patches/PATCH-008-pb-values-to-a-local-pin-file-and-three-signals.md`
  (Problem, Fix, the audit, Failing Tests and the red/green evidence per item).
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-044-the-0-3-0-release-the-spectral-monochrome-mixer.md`,
  its Licence and Provenance Findings and the maintainer's answers to Open Questions 1
  (c) and 5 (a). They set the scope: every -PB-derived value out of `src/` and `tests/`,
  prose measurements stay, no history rewrite.
- **Signals:** `semver-check-recipe-does-not-name-the-offline-baseline`,
  `no-fuzz-seed-reaches-the-mix-ca-arm`, `cost-audit-misreports-a-quoted-session-count`
  in `guidance/signals.yaml`.
- **Patch lane:** AGENTS.md "The patch lane" and the handoff/handback contract.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `decisions/DEC-003` — the corpus lives outside the repo; the patch lane: no pixel change.
- `decisions/DEC-009` — a gate's red-proof runs a control green, then a mutation red.
- `decisions/DEC-010` — `toml` is a dev-only dependency; the pin-file reader uses it.
- `decisions/DEC-013` — the delegated-cost handback contract.

### Constraints that apply

- `oracle-must-be-shown-red` — the new gate (`pb-guard`) and each signal fix ship with a
  red before and a control.
- `no-panics-on-untrusted-input` — the new seeds take the develop and demosaic fuzz
  smokes into `mix_strips_shifted`.
- `cost-captured-per-cycle` — cost-audit's message.

## What it does

1. **The -PB values leave the tree.** The M11, Q3 and SL3 manifest entries (sha256, size,
   dnglab checksum, preview pins) and every tier-B pin on those files (the `leica_colour.rs`
   digests, warp sets, Bayer phases, scratch literals and the SL3's bad-column counts; the
   `develop_scratch.rs` lengths) move to `irradiance-local-pins.toml` in the corpus root.
   `tests/support/corpus.rs` merges its `[[file]]` entries and serves its
   `[pins."<path>".<section>]` tables; each test that names a -PB file skips it by name
   without the file. `src/warp.rs`'s test helper and one test there take the CC0 Q2's set
   and a synthetic set; `tests/perf_bench.rs`'s Q3-measured figures become synthetic.
   `scripts/local-pins.py` recreates the pin file from history at `80bc39f`.
2. **A guard.** `scripts/pb-guard.py` (`just pb-guard`, CI `cost-data`): a -PB path beside a
   pin-shaped literal (always), and any value of the local pin file in scope (where it is
   present); `scripts/pb-guard-red-proof.sh`.
3. **Signals.** `just semver-check-offline [baseline]`; three synthetic CA seeds; the
   cost-audit message shows a non-numeric total as written.

## What to attack

1. **The audit.** Grep the tree yourself for every -PB-derived value: the pin file's values
   (`just pb-guard` with `IRRADIANCE_CORPUS_DIR` set), and things the pin file does not hold
   (a dimension, a count, a measured time or memory figure beside a Q3, SL3 or M11 name; a
   value reached through an alias). Do you agree with each "left, with reasons" in the patch?
2. **The moved checks still run.** With the corpus and the pin file, every moved assertion
   runs and passes (look for the "3/3 present" lines with `--nocapture`); without the pin
   file each skips by name; without the corpus every tier-B test skips. Does any test now
   pass vacuously with the pin file present (a pin read but not compared)?
3. **The pins are the registered ones.** Re-extract them from `80bc39f` yourself, or diff the
   recreated file's values against `git show 80bc39f:tests/leica_colour.rs` and the old
   manifest entries. A pin re-measured from today's code would hide a regression.
4. **The pin file never enters git.** `.gitignore`, the generator's refusal of an unignored
   path inside the work tree, and the corpus root being outside the repository.
5. **pb-guard.** Red on main's tree (both checks), green on the branch, and its blind spots:
   is check 1's window and literal shape too loose (false positives) or too tight?
6. **No output change.** `DEVELOP_VERSION` and `MONO_MIX_VERSION` untouched; the only `src/`
   change is in `src/warp.rs`'s `#[cfg(test)]` module.
7. **Signals.** `just semver-check-offline` runs offline against the cached 0.2.7 with both
   feature sets, and refuses a version not in the cache. The CA seeds: a panic planted at the
   top of `mix_strips_shifted` in a scratch copy survives main's seeds and is found by the
   branch's, for both CI fuzz commands; the unplanted tree runs 60 s clean. cost-audit's
   quoted-count message, and the red-proof's new case red on main's `_lib.sh`.

## Out of Scope

- The 0.3.0 release spec, the CHANGELOG and archiving (the ship cycle's job). Merging.
- Prose measurements in rustdoc, the CHANGELOG, specs and docs (the maintainer keeps them).
- SPEC-122 F-1 to F-3, anything under PROJ-007 or PROJ-008.

## Return Criteria — how to hand back

1. Gates you ran, pasted: at least `just validate`, `just cost-audit`,
   `just cost-audit-red-proof`, `just pb-guard`, `just pb-guard-red-proof`, `just gate-audit`,
   `just lint-ci`, `just fmt-check`, and `just test` (bare; it already has all features)
   three ways: with `IRRADIANCE_CORPUS_DIR` set and the pin file present, with it set and
   `IRRADIANCE_LOCAL_PINS` pointing at a missing file, and with it unset.
2. Red before reproduced and green on the branch head.
3. Mutate only in disposable copies; use `/usr/bin/git` for anything you report. Never copy,
   commit or quote a value from the pin file in the repository or the PR.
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
