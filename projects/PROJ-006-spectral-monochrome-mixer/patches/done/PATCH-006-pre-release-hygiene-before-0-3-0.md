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
  id: PATCH-006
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
  created_at: 2026-12-07

references:
  decisions: [DEC-091]             # item 7 amended: perf-bench pads each round's link folder (SPEC-122/F-1)

# Cost: patch + verify are the metered cycles — `just cost-audit` requires a
# real tokens_total on both for a shipped patch. ship is main-loop (null-with-note).
cost:
  sessions:
    - cycle: patch
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 29498365
      estimated_usd: 19.49
      duration_minutes: 36
      recorded_at: 2026-12-07
      notes: "Patch cycle in a side session started by the PROJ-006 orchestrator: six items with their red-proofs (handback-sync red-proof, cost-audit totals cases, the perf-bench padding test, CI fuzz commands on planted crashes, the F-3 fuzz mutant), mutants in scratch copies, the full suite with the corpus (1,224 passed, 0 failed, 1 ignored; 17/17), a local perf-bench rounds reading, PATCH-006, HANDOFF-248, signals, PR 471. Recomputed at ship over the whole transcript afd176bb-e2a9-457f-bb8f-4c7333edc230.jsonl, the cost commit and CI wait included (133 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 270 + cache-creation 267,246 (all 1-hour) + cache-read 29,140,994 + output 89,855, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The patch pass recorded a floor of 27,657,931 tokens and 18.40 USD before its cost commit."
    - cycle: verify
      handoff: HANDOFF-248
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 15112150
      estimated_usd: 10.51
      duration_minutes: 90
      recorded_at: 2026-12-07
      notes: "Independent verify of PATCH-006 at b94658a in a side session started by the PROJ-006 orchestrator, verdict approved with two small fixes (V-1 two cost-audit red-proof cases, V-2 a DEC-091 paragraph with the measured window sweep) and follow-ups V-3 to V-6. Synced from HANDOFF-248 by just handback-sync PATCH-006, then recomputed at ship over the whole transcript 01c11c3d-d11a-4440-9eef-d4f0e4b2d04f.jsonl, the handback commit, push and CI wait included (78 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 168 + cache-creation 181,820 (all 1-hour) + cache-read 14,880,092 + output 50,070, same pricing. The handback recorded a floor of 11,100,455 tokens and 8.11 USD."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 3273232
      estimated_usd: 2.90
      duration_minutes: 35
      recorded_at: 2026-12-07
      notes: "Ship in a side session started by the PROJ-006 orchestrator: CHANGELOG Fixed entry, the patch and verify costs recomputed over their whole transcripts, verify cost synced by handback-sync, follow-ups V-1 to V-6 and item 7 dispositioned (five signal notes), archive, just test with the corpus (1,224 passed, 0 failed, 1 ignored). A FLOOR measured before the ship commit over transcript a6d85d04-88ef-4749-98d5-e00338c2c561.jsonl (28 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 58 + cache-creation 95,502 (all 1-hour) + cache-read 3,163,268 + output 14,404, same pricing. The commit, PR and CI wait come after."
  totals:
    tokens_total: 47883747
    estimated_usd: 32.90
    session_count: 3
---

# PATCH-006: pre-release hygiene before 0.3.0

Pre-release hygiene before 0.3.0, the maintainer's chosen set: three accepted
process-debt signals and SPEC-122's three follow-ups. Tooling, tests, CI and one doc
sentence. No pixel output changes: `DEVELOP_VERSION` stays 9 and `MONO_MIX_VERSION` 1,
and the only `src/` edit is a rustdoc sentence.

## Problem

1. **`just handback-sync` took only a spec** (signal
   `handback-sync-does-not-take-a-patch`). `just handback-sync PATCH-005` exited 1,
   "Unknown argument: PATCH-005", so HANDOFF-239's verify cost was copied into the
   patch by hand and its `synced_at` stayed null. And it resolved the file with
   `find_spec`, which skips `done/`, so the STAGE-041 close got "Spec not found:
   SPEC-122" for an archived spec.
2. **Two fuzz targets had no CI job** (signal `fuzz-targets-without-a-ci-smoke-job`,
   N=4). `develop` and `demosaic`, which carry the colour develop, the mono mixer,
   the developed mix and the threaded develops, ran only by hand; `demosaic` had
   no `just` recipe.
3. **`just cost-audit` did not check totals** (signal
   `spec-cost-totals-not-checked-against-sessions`, N=3). SPEC-117, SPEC-108 and
   SPEC-110 shipped `cost.totals` that left a session out. Building the check found
   a second, worse gap: `find_all_patches` exited 1 for a project with no
   `patches/` folder, and under `set -e` cost-audit's patch loop stopped at
   PROJ-002, so no PROJ-006 patch (PATCH-005) had ever been audited.
4. **perf-bench rounds had a start-path window** (SPEC-122/F-1, signal
   `worktree-path-length-biases-a-cross-binary-timing`). With `--against` both
   binaries start from equal-length links, but they share one absolute path length,
   and SPEC-122's verify measured M11 `mix_plane` at 1.59x in a band of about 8 to
   12 characters of it (99 to 107 for the branch binary, 95 to 99 for main's). The
   link folder's name holds the parent's PID, so one rounds run could read 1,425.7
   ms and the next 1,031.2 ms for the same bytes.
5. **A rustdoc overstated the threads** (SPEC-122/F-2). `develop_with_into_threaded`
   said the developed mix "spawns one thread per band"; `run_bands` spawns
   `bands - 1`, and the calling thread drains the queue too.
6. **The develop fuzz target's scratch-threaded refusal arm did not check dst**
   (SPEC-122/F-3), where the allocating threaded arm does.

## Fix

1. **`scripts/handback-sync.sh`** accepts `SPEC-NNN` or `PATCH-NNN`; when
   `find_spec` finds nothing it looks under `done/` (timelines excluded); the
   project directory is everything up to `projects/PROJ-*`, so a file in
   `specs/done/` or `patches/done/` finds its `handoffs/`. Usage strings, the
   justfile comment, AGENTS.md's handback section and the patch template's Ship
   section say so.
2. **CI** jobs `fuzz-develop` and `fuzz-demosaic` (`rust / fuzz smoke — develop
   (60s)`, `… — demosaic (60s)`), step for step the shape of `fuzz-ifd`.
   **`just fuzz-demosaic`** (app.just) with `mkdir -p` first, and its AGENTS.md
   command block. All eight targets now have a CI smoke job and a recipe.
3. **`scripts/cost-audit.sh`** calls a new `cost_totals_mismatch` (`scripts/_lib.sh`)
   for every shipped spec and patch: tokens must equal the sum exactly, USD in whole
   cents (so 38.04 and 38.040 agree). A missing or null total reads as 0, as
   `write_cost_totals` writes it. It prints `cost.totals disagree: totals read …, the
   sessions sum to …` and records `totals` in the JSON. **`find_all_patches`** and
   **`find_all_specs`** return success on a missing folder, as `find_all_stages`
   already did. Every shipped file passes today (PATCH-005 included, now that it is
   reached).
4. **`examples/perf-bench.rs`**: with `--against`, `link_both` makes one sub-folder
   per child index under the run's link folder, named `p` plus `link_pad(i)`
   underscores, where `link_pad(i) = (17 · i) mod 64` and `i` is the round minus one,
   or `rounds + k − 1` for replacement `k` (`round_child`, `padded_spawn_links` in
   `tests/support/perf_bench.rs`). Both binaries of a round share it. From 3 rounds a
   window under 17 characters holds fewer than half of a row's rounds, and a
   replacement never starts from a length a round used. One stderr line names the
   folder. Removal is `remove_dir_all` of the link folder (it removes links, not
   their targets). Without symlinks (not unix) both binaries still start from their
   own paths. DEC-091 item 7 is amended in place.
5. **`src/develop.rs`**: "spawns one thread for every band but one (the calling
   thread runs a band too)". Doc only.
6. **`fuzz/fuzz_targets/develop.rs`**: on a refused `develop_with_scratch_into_threaded`,
   assert dst still holds its fill.

**Split off: item 7**, the private-items doc links. Measured on `f6483cf`, the
private-items doc build fails on 26 links, not 13: 14 in the `ljpeg` module and 12
newer ones in `color.rs`, `warp.rs` and `demosaic.rs`, most naming items that no
longer exist (`ChromaticShift::resample`, `ChromaticShift::value`, `bilinear_sample`,
`GreenPlane`). Each needs its target looked up, and keeping them fixed needs
`doc-check` to build private items, a gate change. Not small; the signal stays
accepted with the new count.

**Callers wired:** CI `cost-data` runs the new `scripts/handback-sync-red-proof.sh`
beside the cost-audit red-proof; `just handback-sync-red-proof` (app.just) in the
red-proof convention PATCH-005 followed. These are gate test harness, not product
commands or flags.

## Failing Tests

Commit `502acaf` adds every test with no fix (red on main); `fb09d1d` adds the fixes.

- **`scripts/handback-sync-red-proof.sh`** (new) — in a temp copy: (1) PATCH-005
  under `patches/done/` with HANDOFF-239's session taken off and its `synced_at`
  nulled must sync it back, stamp the handoff and leave totals equal to the sum;
  (2) the same patch moved out of `done/`; (3) SPEC-122 under `specs/done/` with
  HANDOFF-247's session taken off; (4) a second run on (1) changes nothing. Red on
  main, rc=1:

  ```
  ✗ archived patch: handback-sync PATCH-005 exited 1: ERROR: Unknown argument: PATCH-005 …
  ✗ active patch: handback-sync PATCH-005 exited 1: ERROR: Unknown argument: PATCH-005 …
  ✗ archived spec: handback-sync SPEC-122 exited 1: ERROR: Spec not found: SPEC-122
  ✗ handback-sync red-proof: 3 scenario check(s) failed (see above)
  ```

  Mutants of the fix (scratch copy), all red: H1 takes only `SPEC-*` (scenarios 1
  and 2), H2 drops the `done/` fallback (1 and 3), H3 restores the old project-dir
  rule (1 and 3: no session appended), H4 skips the totals recompute (3), H5 drops
  the timeline exclusion (3).
- **`scripts/cost-audit-red-proof.sh`** section 3d — SPEC-122's totals one token
  high, one cent low, PATCH-005's one token low: each must fail naming the file
  and "totals"; the same USD written with three decimals must pass. Red on main,
  rc=1: `✗ cost-audit red-proof: spec tokens one high: totals that are not the sum
  of the sessions passed the gate`. With the totals check but the old
  `find_all_patches` it was still red: `✗ … patch tokens one low: totals that are
  not the sum of the sessions passed the gate` — that is how the patch-loop gap was
  found.
- **`tests/perf_bench.rs`** `patch006_each_round_starts_from_a_differently_padded_folder`
  — for 1 to 9 rounds: the two links of every child have equal lengths in one
  folder under the run's; each round's length is distinct; no replacement reuses a
  round's length; from 3 rounds no 16-character window (wider than the widest the
  SPEC-122 verify measured) holds half the rounds; 5 rounds span at least 48
  characters. On main it does not compile (no padding exists). Mutants in a scratch
  copy, all red: P1 padding always 0, P2 step 4, P3 replacements reuse the rounds'
  indices, P4 span 16, P5 step 32.
- **CI fuzz jobs** — each job's command (`cargo +nightly fuzz run <t>
  fuzz/corpus/<t> fuzz/seeds/<t> -- -max_total_time=60`, with the local PATH fix)
  on this branch: `develop` exit 0, 1,416,699 runs in 61 s; `demosaic` exit 0, 1,349,324 runs in 61 s (load 4.3 to 5.5). On a scratch copy with a panic planted at the
  start of `develop_with_into` and of `demosaic_into`: `develop` exit 1, panicked at the planted `src/develop.rs:1905`, "libFuzzer: deadly signal"; `demosaic` exit 1, panicked at the planted `src/demosaic.rs:280`.
- **`fuzz/fuzz_targets/develop.rs`** refusal arm (F-3) — on a scratch copy whose
  `develop_with_scratch_into_threaded` writes `dst[0]` before anything else:
  the new target exits 1, "develop_with_scratch_into_threaded wrote to dst before refusing at 5 threads" (`develop.rs:260`); main's target (`f6483cf`) runs the same mutant 60 s clean, exit 0, 1,349,959 runs. Logs: `patch-006-patch-evidence.txt` in the orchestrator's notes folder.

## Measured (perf-bench, local only)

`perf-bench --rounds 7 --against <a byte copy of itself> --body LEICA-M11 --entry
mix_plane --runs 3 --no-baseline` on the branch, at load 11.0 to 12.6 (other sessions
running; timings only, nothing from the body is committed): ratio **0.998**, ranges
overlapping (self 1,034.2 to 1,187.6 ms, against 1,033.1 to 1,075.2 ms), 4 slow
children per binary left out and replaced. Paddings 17, 38 and 8 (round 2, round 7,
replacement 2) were slow for **both** binaries (1.38x to 1.88x), so on this machine
and base path the slow lengths recur more than once inside 64 characters; SPEC-122's
16-length sweep, 4 characters apart, saw only one window per binary. The padding
still spread the rounds so the median came out of the fast lengths, but "a window
under 17 characters holds fewer than half the rounds" is a claim about one window,
not a guarantee. The verify should probe this (attack 6). Full output in
`patch-006-patch-evidence.txt`.

## Callers checked

- `just handback-sync` (justfile) and `scripts/new-handoff.sh`'s closing hint
  (it already printed `just handback-sync PATCH-NNN`).
- `just cost-audit`, CI `cost-data`, `just status` and `report-weekly` read
  cost-audit or the find helpers. `just validate` passes (128 artifacts) with the
  helpers now reaching every project's patches; `just gate-audit` passes (16
  scripts; it excludes `*-red-proof.sh` by design).
- perf-bench: a run without `--against` spawns from its own path as before; the
  report's fields and the digest gate are unchanged.

## What this does NOT fix

- A rounds run without `--against`, and any timing by hand, still start from one
  path length; the signal stays watch for those.
- The perf AC's "quiet machine" wording (`perf-rounds-ran-on-a-loaded-machine`).
- Item 7, above.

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

- **Branch / PR:** `claude/patch-006-a57160` → PR (see the handoff)
- **Fix summary:** handback-sync takes a patch and an archived file; cost-audit checks
  totals against sessions and now reaches every project's patches; CI fuzzes develop
  and demosaic; perf-bench pads each round's link folder; F-2's doc and F-3's fuzz
  arm. Item 7 split off (26 links, not 13).
- **Gates:** `just test` with the corpus 1,224 passed, 0 failed, 1 ignored, corpus
  17/17; `just lint-ci`, `just lint-fuzz`, `doc-check`, `cargo fmt --check`,
  `just validate`, `just cost-audit`, `just gate-audit`, `name-length-check` and the
  three red-proofs green.
- **New decision emitted:** none; DEC-091 item 7 amended in place.
- **Reflection (1 line):** a gate that loops over projects should be red-proofed on a
  project other than the first, or a loop that stops early passes unseen (PATCH-005
  was never audited).
- **Defect-catch-stage:** `escaped` (each item was found after its code shipped: at
  ships, at closes and by SPEC-122's verify).

## Follow-ups

Raised by the verify (HANDOFF-248) and the patch pass; each gets one disposition at
this ship (AGENTS.md "Where an unresolved follow-up goes").

| id | finding | disposition |
|---|---|---|
| `V-1` | cost-audit-red-proof had no null-totals case and no sub-cent three-decimal case | `fixed` — PR 472, `scripts/cost-audit-red-proof.sh` section 3d |
| `V-2` | DEC-091's "a window under 17 characters holds fewer than half" read as a guarantee, but windows recur | `fixed` — PR 472, DEC-091 item 7 gains the measured sweep |
| `V-3` | Neither 60 s CI fuzz smoke reaches the single-thread developed mix from its seeds: a panic planted at the top of `developed_mix_strips` survived `just fuzz-demosaic 60` (1,734,516 runs) and `just fuzz-develop 60` (1,881,739 runs). Predates this patch. Likely fix: a seed or a target arm that reaches a valid mono-mix develop | `signal: fuzz-ac-does-not-reach-the-new-entries` — a fuzz run that passes without reaching the code it is meant to cover; the fix is one seed or arm, for the next hygiene patch or the 0.3.0 release stage |
| `V-4` | `just handback-sync "PATCH-00*"` exits 0 with "no handoffs found": the glob goes straight to `find -name`. Predates this patch for `SPEC-*` ids too | `signal: handback-sync-does-not-take-a-patch` — residual noted there; the fix is an id-shape check, for the next hygiene patch |
| `V-5` | "A replacement never re-runs from a length a round used" holds only while `--rounds` is 62 or fewer (64 paddings, 2 replacements) | `signal: worktree-path-length-biases-a-cross-binary-timing` — bound noted there; no run uses more than 9 rounds |
| `V-6` | The totals check does not compare `session_count` with the number of sessions | `signal: spec-cost-totals-not-checked-against-sessions` — residual noted there, for the next hygiene patch |
| item 7 | 26 private-item rustdoc links fail the private-items doc build (14 in `ljpeg`, 12 in `color.rs`, `warp.rs`, `demosaic.rs`); split off from this patch | `signal: ljpeg-private-doc-links-break-the-private-items-doc-build` — stays accepted, for a later patch or the 0.3.0 release stage |

## Ship

- Add a CHANGELOG entry under `[Unreleased] → Fixed`.
- Append cost sessions (patch + verify metered; ship null-with-note), then
  compute `cost.totals`.
- `just advance-cycle PATCH-NNN ship`, then `just archive-patch PATCH-NNN`.
- **No stage bookkeeping** — a patch attaches to the project, not a stage.
