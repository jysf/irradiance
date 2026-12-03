---
# A PATCH is a lightweight fix to ALREADY-SHIPPED behavior (a bug or UX
# papercut) that adds NO new feature/command and doesn't warrant a full
# spec + stage. See AGENTS.md "Patch lane" and docs/decisions/DEC-003.
#
# Collapsed cycle: patch -> verify -> ship (design+build fused into one
# test-first pass; the INDEPENDENT verify is KEPT). It uses the same task.*
# schema as a spec, so `just validate`, `just cost-audit`, and `just status`
# treat a patch as first-class.

task:
  id: PATCH-005
  type: patch                      # epic | story | task | bug | chore | patch
  cycle: ship  # patch | verify | ship  (collapsed from a spec's 5)
  blocked: false
  priority: medium
  complexity: S                    # S | M  (an L fix is probably a spec, not a patch)

project:
  id: PROJ-006
  # No `stage:` — a patch attaches to the PROJECT, not a stage.
repo:
  id: irradiance

agents:
  implementer: claude-opus-5  # the patch pass (tier_map.build; DEC-005)
  verifier: claude-opus-5        # independent verify — KEPT (tier_map.verify; a separate session/agent)
  created_at: 2026-12-03

references:
  decisions: []                    # none: tooling fix, no policy change (DEC-048 unchanged)

# Cost: patch + verify are the metered cycles — `just cost-audit` requires a
# real tokens_total on both for a shipped patch. ship is main-loop (null-with-note).
cost:
  sessions:
    - cycle: patch
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 8284255
      estimated_usd: 6.43
      duration_minutes: 20
      recorded_at: 2026-12-03
      notes: "Patch cycle in a side session started by the PROJ-006 orchestrator. Reproduced both failure modes on main, wrote the three-scenario red-proof (red on main), fixed the check (green), wired the just recipe, CI job and AGENTS.md entry, restored legally-RATIONAL in signals.yaml, wrote PATCH-005 and HANDOFF-239, ran validate, cost-audit, gate-audit and the full suite with the corpus (1,183 passed, 0 failed, 1 ignored; corpus 17/17), opened PR 446 and saw CI green. A FLOOR measured over transcript d7b756cb-21e3-4923-ad45-2a158e0e83f2.jsonl just before the cost commit (55 unique message.ids, all claude-opus-5-5, no subagents): input 115 + cache-creation 141,933 (all 1-hour) + cache-read 8,104,061 + output 38,146, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The cost commit and its CI wait come after."
    - cycle: verify
      handoff: HANDOFF-239
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 3044088
      estimated_usd: 3.03
      duration_minutes: 45
      recorded_at: 2026-12-03
      notes: "Independent verify in a side session started by the PROJ-006 orchestrator, verdict approved at cd5d8b5 with notes N-1 to N-4. Copied by hand from HANDOFF-239's handback at ship, because just handback-sync takes only a spec id (signal handback-sync-does-not-take-a-patch). Its own FLOOR over transcript 005043d3-de7e-4a90-896d-6cdd28ea79a1.jsonl (23 unique message.ids, all claude-opus-5-5, no subagents): input 48 + cache-creation 107,519 (all 1-hour) + cache-read 2,916,700 + output 19,821."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 4870301
      estimated_usd: 4.07
      duration_minutes: 30
      recorded_at: 2026-12-03
      notes: "Ship in a side session started by the PROJ-006 orchestrator: CHANGELOG Fixed entry; N-1 closed with red-proof scenarios 4 and 5 (target dir from a cargo config and from CARGO_BUILD_TARGET_DIR), red under the env-only half-fix M5 and green on the real check, in scratch copies; N-2 closed by naming the failed step in the check and pinning step 2 in scenario 3; N-3 closed in the red-proof's control and summary; N-4 closed per the patch template; one signal; STAGE-042 backlog line; archive; brag; just test with the corpus 1,183 passed, 0 failed, 1 ignored, 17/17. The patch and verify figures are their own recorded floors, not re-summed. A FLOOR measured before the ship commit over transcript 662542ec-b867-4ef2-91e5-6399ae48844f.jsonl (34 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 73 + cache-creation 116,175 (all 1-hour) + cache-read 4,732,445 + output 21,608, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The commit, PR and CI wait come after."
  totals:
    tokens_total: 16198644
    estimated_usd: 13.53
    session_count: 3
---

# PATCH-005: the package check inspects the archive it built

STAGE-042 finding 5 (from the external review at 7f0b584). Tooling only: no
`src/` change, no pixel change.

## Problem

`scripts/package-targets-check.sh` (SPEC-055, DEC-048) runs `cargo package` and
then reads the archive from a hard-coded `$ROOT/target/package/<name>-<version>.crate`.
Cargo writes the archive under the target dir it was given, so the path is only
right when that dir is `$ROOT/target`. Two failure modes, both reproduced on
`origin/main` at aaff9e5:

- **Missing archive.** With `CARGO_TARGET_DIR` outside the repo, the check fails
  on a clean tree:

  ```
  ✗ package-targets check: cargo package succeeded but …/target/package/irradiance-0.2.7.crate is missing
  rc=1
  ```

- **Stale archive.** With `CARGO_TARGET_DIR` outside the repo and an archive of
  the same version left under `$ROOT/target/package/` (planted here: one built from
  the pre-SPEC-055 manifest, `required-features` stripped), the check inspects that
  archive, not the one it built, and reports a false red on a clean tree:

  ```
  ✗ package-targets check: the PACKAGED crate's default build produced executable(s): irr — 'cargo install irradiance' would install them
  rc=1
  ```

  The same tree with `CARGO_TARGET_DIR` unset passes, so the verdict was about the
  planted file. The reverse is worse, and the red-proof's scenario 3 shows it: a
  stale *good* archive hides a package that cannot build (a false green).

## Fix

- **`scripts/package-targets-check.sh`** — step 2 now runs
  `cargo package … --target-dir "$TMP/package-target"` and reads the archive from
  `$TMP/package-target/package/`. `$TMP` is the run's own `mktemp -d`, removed on
  exit, so the archive inspected is the archive this run built. The header says
  why. Steps 1, 3 and 4 (the default build, the positive control and the
  deliberate-fault check) are unchanged.
- **`scripts/package-targets-check-red-proof.sh`** (new) — the failing test,
  described below.
- **Callers wired:** `just package-targets-check-red-proof` (app.just), a CI job
  `package-surface-red-proof` beside `package-surface`, and an AGENTS.md entry
  beside the check's. The recipe is gate test harness in the repo's existing
  red-proof convention, not a product command or flag.
- **Folded in, separate commit:** `guidance/signals.yaml` line 287 read
  "legally-1.36NAL"; restored to "legally-RATIONAL". The SPEC-117 ship commit
  20c99f5 replaced `RATIO` with `1.36` on that one line; it changed no other
  existing line of the file.

**No `DEC-*`.** The fix changes where the check finds the archive, not what it
enforces.

## Failing Tests

- **`scripts/package-targets-check-red-proof.sh`** — runs the check over temp
  copies of the crate (the check copied in, so its `$ROOT` is the copy) with
  `CARGO_TARGET_DIR` pointed outside the copy. Every scenario runs, so one run
  shows every failure mode.
  1. **Control** — a clean copy, nothing planted: the check must pass.
  2. **Stale bad archive** — an archive built from the pre-SPEC-055 manifest
     planted at `copy/target/package/`: the check must still pass.
  3. **Stale good archive over a broken package** — the copy's `include` narrowed
     to `/src/lib.rs` and `/src/bin/*.rs`, so the packaged crate has no module
     files and cannot build; a clean archive planted as in 2. The check must fail,
     at the packaged build.
  4. **Stale bad archive, target dir from a cargo config** (added at ship, N-1) —
     as 2, but the target dir is `build.target-dir` in the copy's
     `.cargo/config.toml`, with `CARGO_TARGET_DIR` unset. The check must pass.
  5. **Stale bad archive, target dir from `CARGO_BUILD_TARGET_DIR`** (added at
     ship, N-1) — as 2, with `CARGO_TARGET_DIR` unset. The check must pass.

**Red on main** (commit 82e3f1f: red-proof added, check unchanged), rc=1:

```
✗ control: … the check failed on a clean crate (rc 1): ✗ package-targets check: cargo package succeeded but …/s1/target/package/irradiance-0.2.7.crate is missing
✗ stale bad archive: … it inspected the planted …/s2/target/package/irradiance-0.2.7.crate, not the archive it built (rc 1): ✗ package-targets check: the PACKAGED crate's default build produced executable(s): irr …
✗ stale good archive: the copy's package omits every module and cannot build, yet the check passed … ✓ package-targets check (…)
✗ package-targets-check red-proof: 3 scenario(s) failed — the check does not inspect the archive it built (see above)
```

**Green after** (commit 4c349cb), rc=0:

```
✓ package-targets-check red-proof: with CARGO_TARGET_DIR outside the crate, the check passes a clean crate (control), ignores a stale bad irradiance-0.2.7.crate planted under target/package (no false red), and fails a package that cannot build despite a stale good archive planted there (no false green).
```

The two direct reproductions above, re-run on the real tree after the fix, both
pass (rc=0), as does `./scripts/package-targets-check.sh` with `CARGO_TARGET_DIR`
unset.

## Callers checked

- `just package-targets-check` (app.just) — calls the script; passes.
- CI `package-surface` job — calls the script with no `CARGO_TARGET_DIR`; passes
  locally the same way, and on this PR's CI.
- New: CI `package-surface-red-proof` job and `just package-targets-check-red-proof`.
- Release steps — the release specs (SPEC-042, SPEC-088, SPEC-090, SPEC-095) run
  `just package-targets-check` as a pre-flight; the recipe is unchanged, so they
  still work. `projects/_templates/release-spec.md` does not name it.
- AGENTS.md's command list and `Cargo.toml`'s comment name the script; both are
  still accurate. `just gate-audit` still passes (16 gate scripts); it excludes
  every `*-red-proof.sh` by design, so the new script is not in its scan.

## What this does NOT fix

- Steps 1, 3 and 4 still build in the caller's target dir. They read executable
  paths from cargo's JSON stream, so they never depended on `$ROOT/target`.

## Verification (independent — KEPT)

Run in a SEPARATE session/agent from the patch pass. This is the one discipline
the framework retrospective proved catches real defects; it is non-negotiable
for a patch. Handoff: `HANDOFF-239`.

- Run the project's full gate suite (tests, lint/format, and any security/
  dependency gates the repo defines).
- Confirm the failing tests now pass and no existing test regressed.
- Output: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Patch Completion

- **Branch / PR:** `fix/patch-005-package-check-inspects-its-own-archive` → PR 446
- **Fix summary:** the package check passes a fresh temp target dir to `cargo package` and inspects the archive there, so `CARGO_TARGET_DIR` set elsewhere no longer gives a missing-archive failure or a verdict about a stale archive; a three-scenario red-proof (red on main, green after) runs in CI.
- **New decision emitted:** none.
- **Reflection (1 line):** a check that reads a file another command wrote should tell that command where to write it, not assume the default; passing one dir to both closes the class.
- **Defect-catch-stage:** `escaped` (found by the external review at 7f0b584, after SPEC-055 shipped).

## Ship

*Ship cycle, 2026-12-03, in a side session started by the PROJ-006 orchestrator,
branch `claude/patch-005-ship-4174b4`, cut from `origin/main` at af03ec0.*

- **CHANGELOG:** `[Unreleased] → Fixed` entry added ("The package check inspects
  the archive it built").
- **N-1 (red-proof only drove `CARGO_TARGET_DIR`): closed.** Scenarios 4 and 5
  above, through one `run_check copy source` helper that unsets the other
  target-dir variables so the caller's environment cannot choose the source.
  Shown to discriminate in scratch copies of the worktree (never the tracked
  tree); script and full output in the session notes folder as
  `patch-005-ship-mutants.sh.txt` and `patch-005-ship-mutants-output.txt`:
  - **M0**, the real check: ✓, rc=0.
  - **M5**, the env-only half-fix (no `--target-dir`; archive read from
    `${CARGO_TARGET_DIR:-$ROOT/target}/package/`): scenarios 1 to 3 pass, 4 and
    5 ✗ ("the PACKAGED crate's default build produced executable(s): irr", the
    planted archive), rc=1. The pre-ship red-proof from `origin/main` passes the
    same mutant (rc=0): that is the gap N-1 named.
  - **M3**, `--target-dir` dropped, path kept: all five ✗, rc=1.
- **N-2 (scenario 3's grep matched a build failure at any step): closed.** The
  check's `executables_of` now takes the step's name and a failed build says
  "cargo build … failed in step N, …"; scenario 3 wants "failed in step 2, the
  packaged crate's default build". Under M7 (the check fails at once with
  "cargo build x failed"), scenario 3 is now ✗ "not at step 2's build"; the old
  `cargo build .* failed` grep would have accepted that text.
- **N-3 (control failure double-counted and blamed on the archive): closed.**
  The control's name check runs only when the control passed, so a failed
  control counts once; when the control failed, the summary says the check does
  not pass a clean crate, so the other scenarios cannot say which archive it
  inspects. Under M3 and M7 the summary now reads that way.
- **N-4 (HANDOFF-239 carried `stage: STAGE-XXX`): closed.** The patch template
  says a patch has no `stage:`, so the line is replaced by the template's
  comment. `scripts/new-handoff.sh` falls back to `STAGE-XXX` for a patch, and
  the four PATCH-002 to PATCH-004 handoffs carry it too; left as they are.
- **Cost:** 16,198,644 tokens, 13.53 USD over three sessions (patch 8,284,255, verify 3,044,088, ship 4,870,301 floor). Patch and verify are their own recorded floors; the verify
  session is transcribed by hand from HANDOFF-239 because `just handback-sync`
  takes only a `SPEC-NNN` (signal `handback-sync-does-not-take-a-patch`). The ship session is measured below.
- **Archived** with `just archive-patch PATCH-005`. STAGE-042's PATCH backlog
  line is ticked; finding 6 is the stage's only pending item.

### Reflection

- **What the verify caught that the patch missed:** the red-proof tested the fix
  through one of the three ways cargo takes a target dir, so a narrower fix would
  have passed it. A red-proof for "uses the path it was given" should drive every
  source of that path, not the most common one.
- **What would make this class faster:** a patch's red-proof list could name the
  inputs the fix claims to handle, so the verify can check one against the other.
