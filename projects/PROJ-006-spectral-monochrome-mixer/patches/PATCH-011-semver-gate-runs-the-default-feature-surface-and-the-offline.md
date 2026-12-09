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
  id: PATCH-011
  type: patch                      # epic | story | task | bug | chore | patch
  cycle: patch                     # patch | verify | ship  (collapsed from a spec's 5)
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
  created_at: 2026-12-09

references:
  decisions: []                    # add a DEC only when there's a real decision

# Cost: patch + verify are the metered cycles — `just cost-audit` requires a
# real tokens_total on both for a shipped patch. ship is main-loop (null-with-note).
cost:
  sessions: []
  totals:
    tokens_total: 0
    estimated_usd: 0
    session_count: 0
---

# PATCH-011: semver gate runs the default feature surface and the offline baseline moves to 0.3.0

## Problem

Findings 4 and 5 of the irradiance code review (the library findings are
PATCH-010):

4. `scripts/semver-checks-guarded.sh` labels its first run "default features"
   but passed no `--default-features`. cargo-semver-checks then applies its
   heuristic and enables every feature but `unstable`, `nightly`, `bench`,
   `no_std` and the underscore ones, so the opt-in `write` feature was on in
   that run. An API moved behind `write` was invisible to both runs.
5. `app.just` still defaulted `semver-check-offline` to baseline `0.2.7`
   although 0.3.0 shipped (2026-12-08), and AGENTS.md carried the stale
   example (written as `baseline="0.2.7"`, which `just` does not read as a
   named argument: recipe arguments are positional).

## Fix

4. The first run passes `--default-features`; the second keeps
   `--all-features`; the positive-check-count guard still applies to each.
   `scripts/semver-guard-red-proof.sh` (`just semver-guard-red-proof`) builds
   a throwaway crate with a non-default `write` feature: the honest crate
   passes, a crate with an API moved behind `write` fails in the default run
   only, and the guard with the flag removed passes it (the gap).
5. The default baseline is `0.3.0`, the latest published version (crates.io
   index, 2026-12-09). The explicit first argument and the offline-only,
   refuse-when-uncached behaviour are unchanged; the recipe never substitutes
   an older cached version. AGENTS.md's example is the positional form.
   Historical records (CHANGELOG, signals, closed specs) keep 0.2.7.
   **Limitation:** 0.3.0 is not in the local registry cache on this host (only
   0.2.1 to 0.2.7), so the default now refuses, naming the path, until the
   maintainer caches it; this patch does not download it.

## Failing Tests

- `scripts/semver-guard-red-proof.sh`: the `red` case fails on the unfixed
  guard (the `unfixed` case is that guard, exit 0) and passes on the fixed one,
  with the honest control green on both.
- Selection of the baseline: `just semver-check-offline` before reports
  `irradiance v0.2.7 -> v0.3.0`; after it refuses naming
  `irradiance-0.3.0`.

## Verification (independent — KEPT)

Run in a SEPARATE session/agent from the patch pass. This is the one discipline
the framework retrospective proved catches real defects; it is non-negotiable
for a patch.

- Run the project's full gate suite (tests, lint/format, and any security/
  dependency gates the repo defines).
- Confirm the failing tests now pass and no existing test regressed.
- Output: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Patch Completion

*Filled at the end of the patch pass, before verify.*

- **Branch / PR:**
- **Fix summary:** <one or two lines>
- **New decision emitted:** `DEC-NNN` (only if a real decision was made)
- **Reflection (1 line):** what would make this class of fix faster next time?
- **Defect-catch-stage:** where the bug this patch fixes was caught —
  `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) —
  one word, for the cross-project defect-escape distribution. (A patch usually
  fixes an `escaped` defect; that's the signal a behavioral pre-flight was missed.)

## Ship

- Add a CHANGELOG entry under `[Unreleased] → Fixed`.
- Append cost sessions (patch + verify metered; ship null-with-note), then
  compute `cost.totals`. `just handback-sync PATCH-NNN` transcribes the verify
  handoff's handback into `cost.sessions` and recomputes the totals;
  `just cost-audit` fails if the totals are not the sum of the sessions.
- `just advance-cycle PATCH-NNN ship`, then `just archive-patch PATCH-NNN`.
- **No stage bookkeeping** — a patch attaches to the project, not a stage.
