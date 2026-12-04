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
  to_agent: claude-opus-5-5         # corrected to the model that ran; from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-03
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: PATCH-005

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 3044088            # REAL combined count — what cost-audit reads
  estimated_usd: 3.03              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 45
  branch: verify/patch-005-package-check-inspects-its-own-archive
  pr: 447
  completed_at: 2026-12-03
  notes: "Independent verify of PATCH-005 at cd5d8b5, in a side session started by the PROJ-006 orchestrator. A FLOOR measured over transcript 005043d3-de7e-4a90-896d-6cdd28ea79a1.jsonl just before the handback commit (23 unique message.ids, all claude-opus-5-5, no subagents): input 48 + cache-creation 107,519 (all 1-hour) + cache-read 2,916,700 + output 19,821, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The commit, push, PR and CI wait come after. Verdict approved at cd5d8b5 with four non-blocking notes (N-1 to N-4)."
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

*Filled in by the receiving agent (claude-opus-5-5, a separate session from the
patch author). Every result below was reproduced by this agent; none is copied
from PATCH-005's evidence.*

### Execution notes

- **Branch / PR:** `verify/patch-005-package-check-inspects-its-own-archive`, PR 447, stacked on `fix/patch-005-package-check-inspects-its-own-archive` (PR 446)
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** yes
- **For `verify`:** ✅ APPROVED at `cd5d8b5` (four non-blocking notes, N-1 to N-4)

#### 1. Red on main, green on the patch: my own commands

Scratch clones of `origin/main` (aaff9e5) and the patch head (cd5d8b5) in the
session scratchpad. Fixture archives were built from main's sources: a "bad"
one with `required-features` stripped, and a "good" clean one. `CARGO_TARGET_DIR`
was set outside each clone.

- **A. Missing archive** (clean clone): main rc=1, "cargo package succeeded but …/main/target/package/irradiance-0.2.7.crate is missing". Patch rc=0.
- **B. Stale bad archive** planted at `clone/target/package/`: main rc=1, a false red ("the PACKAGED crate's default build produced executable(s): irr"). Patch rc=0.
- **C. Stale good archive over a broken package** (`include` narrowed to `/src/lib.rs` and `/src/bin/*.rs`): main rc=0, a **false green**. Patch rc=1, "cargo build  failed (rc 101): could not compile `irradiance` (lib) due to 11 previous errors".
- **D. `CARGO_TARGET_DIR` unset**: both rc=0.
- **Config-based target dir** (attack 4), with a stale bad archive planted in both `clone/target/package` and the configured dir: `build.target-dir` in a `.cargo/config.toml` gives main rc=1 (false red) and patch rc=0. `CARGO_BUILD_TARGET_DIR` gives main rc=1 and patch rc=0. `--target-dir` beats both.

#### 2. The red-proof discriminates

Each mutant ran in a `git archive` copy of the patch head, never in the tracked tree.

- **M0** (unmutated): ✓, rc=0.
- **M1** (main's check restored): all 3 scenarios ✗, rc=1.
- **M2** (archive path hard-coded back to `$ROOT/target/package`, `--target-dir` kept): all 3 ✗.
- **M3** (`--target-dir` dropped, path kept): all 3 ✗.
- **M4** (packaged build skipped): scenario 3 ✗.
- **M5** (no `--target-dir`; path set to `${CARGO_TARGET_DIR:-$ROOT/target}`): ✓. This is an env-only half-fix, and the red-proof passes it. See N-1.
- **M6** (check exits 0 with no output): control and scenario 3 ✗.
- **M7** (check always fails with a "cargo build x failed" message): control and scenario 2 ✗.
- **M9** (bogus flag on the check's `cargo package`): all ✗. An unrelated packaging failure cannot pass, because scenario 3's grep wants `cargo build`, not `cargo package`.
- **M10** (crate made unpackageable via a missing `readme`): ✗ "could not build a fixture archive". No vacuous pass.

**Scenario 3 fails at step 2, not step 1** (attack 3). A narrowed-include copy's full-src `cargo build` succeeds (rc=0). A `bash -x` trace of the check shows step 1's build, then `cargo package --target-dir …/package-target`, then the failing build of the unpacked crate. See N-2.

**The red-proof doesn't write to the working tree.** `git status --porcelain` was empty after `just package-targets-check-red-proof` in this worktree.

#### 3. The positive control and the deliberate-fault check still bite

Run on the patched check, in scratch copies:

- **`required-features` removed from Cargo.toml:** step 1 fires.
- **Detector made blind** (prints no executables): "positive control failed".
- **Red mutation turned into a no-op:** "red mutation did not land".

#### 4. Temp-dir handling

macOS `/usr/bin/mktemp` ignored `TMPDIR` here, so I put a `mktemp` shim on PATH that creates `…/tmp with space/run x.XXXXXX`, a path with spaces. With the repo path and `CARGO_TARGET_DIR` also containing spaces:

- check pass: 0 temp dirs left over;
- check fail (scenario-C copy): 0 left over;
- SIGTERM mid-run (1 dir during the run): 0 left over, rc 143;
- red-proof pass: 0 left over;
- two concurrent checks on the same copy: both rc=0, 0 left over.

One `mktemp -d` per run, so there are no fixed names to collide.

#### 5. Callers

- `just package-targets-check`: unchanged recipe; ✓ in this worktree.
- `just package-targets-check-red-proof`: new; ✓ in this worktree.
- **CI:** `package-surface` is unchanged. `package-surface-red-proof` is new, with the same shape as `licenses-red-proof` and `docs-red-proof` (checkout, stable toolchain, one script). It is not a duplicate: no other job runs this script. Both jobs pass on PR 446 at cd5d8b5 (26/26 checks pass).
- **Release specs:** SPEC-042, SPEC-073, SPEC-077, SPEC-083, SPEC-088, SPEC-090 and SPEC-095 call `just package-targets-check`. The recipe is unchanged, so they still work.
- **Other references:** `gate-audit.sh` excludes `*-red-proof.sh` by design. Cargo.toml's comment and AGENTS.md are still accurate.

#### 6. The signals fix

`guidance/signals.yaml` has numstat 1/1 against main. The only change is `legally-1.36NAL` back to `legally-RATIONAL`. 20c99f5 changed only that one existing line; its other `1.36` is on an added line, line 2306, which is legitimate SPEC-117 ship text. No other `1.36` corruption is in the file.

#### 7. Scope

The diff is `.github/workflows/ci.yml`, `AGENTS.md`, `app.just`, `guidance/signals.yaml`, the two new scripts, PATCH-005 and HANDOFF-239. Nothing under `src/`, nothing in PROJ-007 or PROJ-008, no CHANGELOG entry, no archive.

#### Gates (this worktree, at cd5d8b5 plus this handback)

- `just validate` ✓ (123 artifacts; one pre-existing advisory about SPEC-061 depending on SPEC-057)
- `just cost-audit` ✓
- `just gate-audit` ✓ (16 gate scripts)
- `shellcheck` on both scripts: clean
- `just package-targets-check` ✓
- `just package-targets-check-red-proof` ✓
- `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just test` (bare): rc=0, **1,183 passed, 0 failed, 1 ignored** across 69 test binaries; corpus **17/17 present**, with exiftool and dnglab on PATH and no tier-B skips.

#### Non-blocking notes

- **N-1.** The red-proof only drives `CARGO_TARGET_DIR`. An env-only half-fix (M5) passes it, although it would still read a stale archive when the target dir comes from `build.target-dir` or `CARGO_BUILD_TARGET_DIR`. The shipped fix (`--target-dir`) handles those (shown above), but no committed test pins it. A fourth scenario using `CARGO_BUILD_TARGET_DIR` would close it.
- **N-2.** Scenario 3's grep, `cargo build .* failed`, matches a build failure at any step (1, 2, 3 or 4), not only the packaged build. It is correct today, because step 1 builds the full src and steps 3 and 4 never run after step 2 fails (confirmed by trace). Pinning the check's step-2 message would make the assertion say what its error text claims.
- **N-3.** Cosmetic. When the control fails, the red-proof also prints "control: the check passed but did not name irradiance-0.2.7", and the summary counts that as a second "scenario". It also says "the check does not inspect the archive it built" even when the cause is unrelated (M7, M9). The rc is right in every case; only the wording misleads.
- **N-4.** HANDOFF-239's front matter has `project.stage: STAGE-XXX`, a template placeholder. Patches attach to the project, so this is harmless, but it could be dropped or set at ship.

### Cost self-report

- **Tokens (total):** 3,044,088 (a floor measured before the commit, push and CI wait)
- **Estimated USD:** 3.03
- **Duration (minutes):** 45
- **Source of the number:** harness transcript `005043d3-de7e-4a90-896d-6cdd28ea79a1.jsonl`, each message.id counted once at its largest output_tokens; 23 messages, all claude-opus-5-5, no subagents

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none. The verifier made no code changes.
- **Follow-up work identified:** N-1 and N-2 together are one small red-proof hardening (an XS patch, or fold it into a later package-check touch). Not a blocker.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the handoff. macOS `mktemp` ignoring `TMPDIR` cost one re-run of the temp-dir probes; a shim was needed to observe the temp dirs.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Check first that each probe can observe what it claims to (the TMPDIR count, and a "package fails" mutant that actually made packaging fail) before trusting a zero.
