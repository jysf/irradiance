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
  id: HANDOFF-224
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-11-30
  status: completed                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-111

project:
  id: PROJ-006
  stage: STAGE-041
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
  status: completed                     # completed | blocked | rejected
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 16873806               # REAL combined count — what cost-audit reads
  estimated_usd: 11.66              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 119
  branch: verify/spec-111-green-ring
  pr: 408
  completed_at: 2026-11-30               # YYYY-MM-DD
  notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript 6612bbef-1c86-4c14-a3cb-a999087e3aab.jsonl (84 unique message.ids, all claude-opus-5-5, no subagents): input 170 + cache-creation 210,873 (all 1-hour) + cache-read 16,612,845 + output 49,918, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp at measurement. The commit, PR and CI wait come after."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-11-30
---

# HANDOFF-224: Move every other colour caller onto the four-row green ring

## Delegation Summary

`claude-opus-5` (acting as architect, the PROJ-006 orchestrator) hands `SPEC-111` to a
cold `claude-opus-5-5` session (acting as verifier) for the **`verify`** cycle of the
build in PR 407 (`feat/spec-111-green-ring`, HANDOFF-223's handback).

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-111-move-every-other-colour-caller-onto-the-four-row-green-ring.md`, judged as designed (PR 406).
- **Build handback:** `HANDOFF-223` (five mutants, the sweep, four deviations, two missed pins moved).

### Decisions that apply

- `DEC-094` (proposed) — the rule this spec builds.
- `DEC-093` — the ring, the type parameter, why four rows.
- `DEC-091` — the measurement rule the ceilings are written against.
- `DEC-060` §2, `DEC-084` item 6, `DEC-088` item 4 — the exact developed-mix scratch.

### Constraints that apply

- `no-panics-on-untrusted-input`, `oracle-must-be-shown-red`.
- The `-PB` Q3, M11 and SL3 carry no licence: only digests and timings may be committed.

### Prior related work

- `HANDOFF-223` — the build.
- `PR 407` — https://github.com/jysf/irradiance/pull/407

## Expected Deliverables

### The verify contract

You are **not** the agent that implemented this. Review it cold.

- Every acceptance criterion and `DEC-094` item clause by clause; ring correctness at
  heights 1 to 4, `_rows_` edges, single-row strips, every Bayer phase, odd
  `ActiveArea` offsets, thread counts that do not divide the height.
- Bit-identity on a main-versus-branch corpus sweep with irregular tilings, every pin,
  `just perf-bench` exit 0.
- The pre-registered peaks and five alternating time rounds against 1.04×.
- The build's five mutants and the verifier's own.
- Fix what you find with tests on `verify/spec-111-green-ring`, and open the verify PR
  against the build branch.
- Output exactly ONE of: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Dropping the developed mix's strips (`DEC-094` option D), threaded sensor-geometry
  entries, the warped colour develop's bounds table, a new baseline.
- PROJ-007 and PROJ-008 files.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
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

- **Branch / PR:** `verify/spec-111-green-ring`, PR 408 (https://github.com/jysf/irradiance/pull/408) against `feat/spec-111-green-ring`
- **Completed at:** 2026-11-30
- **All acceptance criteria met?** Yes, AC1 to AC10, re-checked independently at the build head b5371a5 (CI on PR 407 all green, 25 of 25 checks).
- **For `verify`:** ✅ APPROVED (at 8e9cb63; `src/` there differs from the build head only in two doc lines). One test gap found and closed (V-1), one coverage extension (V-2).

**V-1, the ring's row cap and the scratch formula were not tied by any test (commit 8e9cb63).**
- The build's mutant 2 (`GreenRing::rows` returning 4 for every height) was red only on `green_ring_rows_never_exceed_the_height`, which asserts the number, not a consequence. Under it, the developed mix on a plane of 1 to 3 rows needs `(8 + 4)·w` of strip work while `scratch_len` gives `(8 + h)·w`, so both develop entries refuse. No test ran the developed mix under four rows.
- `verify_the_mix_on_planes_under_four_rows` (`tests/developed_mix.rs`): heights 1 to 6 on the width-8 fixture, both entries on exactly `scratch_len`, equal to the oracle and `Ok`, and `scratch_len = 8·(min(h, 4) + 8)`. Passes on the build; red under mutant 2 and under my v11.

**V-2, ring coverage the AC1 and AC2 fixtures leave out (commit 8e9cb63).**
- `ring_equals_the_plane_on_narrow_planes_and_every_band` (`src/demosaic.rs`): widths 1 to 6 and 9 (all-border planes; AC1 and AC2 use 13 and 65), heights 1 to 9, four Bayer phases, `ActiveArea` origins (0,0), (1,0), (0,1), (1,1), (3,5) where they fit. The whole plane through `develop_color_fused`, and every band `s0..s1` (so every `_rows_` range and every thread band: first row, last row, single rows) on exactly `band_work_len::<GreenRing>` samples pre-filled with `0xA5A5`, each compared with the plane oracle's whole-plane sequence filtered to the band. A green read that wrapped to a stale or unwritten slot would differ. Passes.
- Doc: `fused_interpolate_red_blue` and `fused_diagonal_directed` still said "the green plane"; now "the green store `G`".

**Clause by clause.**
- `DEC-094` item 1: `develop_color_fused` allocates one `(RING + min(h, 4))·w` buffer and takes no `green`; `develop_color_with` and `srgb_linear_plane_shifted` allocate no plane (diff read; `GreenPlane` is `#[cfg(test)]`, so no production path can reach it and still compile).
- Item 2: every production band caller goes through `develop_rows_banded`/`develop_rows_banded_in`, both `GreenRing`: `_rows_` with and without CA (`srgb_linear_plane_rows_with`, `srgb_linear_plane_rows_shifted`), `develop_color_bands_with`, `demosaic_into_threaded`, `mix_strips_with`, `mix_strips_shifted`, and the warped band. `develop_rows_banded_ring_in` is folded in.
- Item 3: `GreenRing::rows(h) = min(h, 4)`; for `h < 4` the slots are `0..h` and `y & 3 = y`.
- Item 4: `mix_strip_work_len(w, h) = w·(min(h, 4) + 8)`, `R` unchanged; `scratch_len` is `T + R` / `A + max(A, T + R)`. AC6 literals (240, 160, 39,456, 240, 220) hold; `scratch_len_never_grows` passes.
- Item 5: `GreenPlane`, `develop_rows_banded_plane_in`, `develop_color_fused_plane` are `#[cfg(test)]`.
- Option A: `scratch_len` smaller on every file without an applied warp, CHANGELOG `[Unreleased]` "Changed" entry present and accurate (M11 5,025,472 to 114,432 matches the sweep).
- AC5: `DEVELOP_VERSION` `"8"`, `MONO_MIX_VERSION` `"1"`; no `Cargo.toml` change; refusal tests pass unchanged in `just test`.
- Scratch forms allocate nothing: `tests/develop_scratch_alloc.rs` unchanged and green in `just test` (it runs the alloc binaries a second time in debug).

**Bit-identity.**
- `main` pinned in its own worktree at 33d8f64 (the build's base), the branch at b5371a5 in another, each with its own `target/`.
- My sweep: the design's binary extended with single-row strips at the first and last rows, `0,1,2,h−2,h−1,h` edges, a one-row head then odd 3-row strips, 5-row strips, three more seeded irregular tilings (steps up to 13, 97 and 2,048; the 13 one on files under 30 MP), colour threaded at T = 1, 2, 3, 5, 7, 8, 13, 64 and `demosaic_into_threaded` at T = 2, 3, 5, 7, 8, 13, 64.
  - 16 DNGs, 1,094 lines a side, 1,035 s each. All 1,062 output lines identical (640 digests, 422 refusals).
  - 16 `SCRATCHLEN` lines differ, every one smaller and equal to `12·w`: the eight files without an applied warp under both framings (M11 5,025,472 to 114,432; 5D Mark III 3,119,840 to 71,040; Pixel 4a 2,124,864 to 48,384; M Monochrom 2,748,832 to 62,592; Typ 246 and M10 3,153,568 to 71,808; D300S 2,293,504 to 52,224; K-3 III Mono 3,322,208 to 75,648). The build's count (16, not the design's 18) is right.
  - Within the branch's own output, 934 checks: every tiling equals its whole plane, every threaded colour and demosaic line equals its single-thread line, every scratch-form mix equals the allocating form. 0 differ.
- `just test` with the corpus at 8e9cb63: 67 binaries, 1,107 passed, 0 failed.
- `just perf-bench` at the defaults at the verify head: exit 0 against the committed baseline (every digest), 543 s. Recorded as `reports/perf/spec-111-verify.toml` (its `built_from` says `-dirty` because the two verify tests were not yet committed; `src/` differed only in the two doc lines).

**Peaks (AC8, my sweep over `stage-041-baseline.toml`).**
- Q2: `srgb_plane_u16` 471.9 MB, 0.833; `srgb_plane_f32` 756.5, 0.889; `mix_plane` 282.1, 0.749.
- Q3: 579.4, 0.828; 942.3, 0.887; 337.4, 0.737.
- SL3: 567.0, 0.825; 930.0, 0.885; 325.0, 0.729.
- M11: `srgb_plane_u16` 589.5, 0.830; `srgb_plane_f32` 952.0, 0.887; `mix_plane` 347.8, 0.742; `colour_u16` 588.9, 0.830; `colour_u16_threaded` 592.0, 0.832; `colour_f32` 950.7, 0.887; `colour_f32_threaded` 953.8, 0.889; `developed_mix` 347.7, 0.973; `developed_mix_scratch` 347.5, 0.972.
- Pixel 7 Pro: `srgb_plane_u16` 106.6, 0.824; `srgb_plane_f32` 174.8, 0.886; `mix_plane` 61.3, 0.730; `colour_u16` 106.2, 0.825; `colour_u16_threaded` 107.1, 0.825; `colour_f32` 173.7, 0.885; `colour_f32_threaded` 174.5, 0.885.
- Every target met (≤ 0.86, 0.91, 0.78, 0.985). Every other row ≤ 1.0028× its `spec-110-verify.toml` peak (worst Q2 `colour_u16_threaded`). Sanity time: worst row SL3 `unpack` (untouched) at 1.039× of SPEC-110's (≤ 1.10).

**Time (AC9).** Five alternating rounds, `main` 33d8f64 against the build head b5371a5, the build's `rounds.sh` unchanged (round 1 `main` first, round 2 the branch first, and so on), one `perf-bench` child per row, best of 5. None of my jobs ran during the perf-bench sweep or the rounds (21:02 to 21:33); the user's Safari and WebKit held about two cores; load 2.9 to 5.7. No `ERROR` or `MISMATCH`. Median of the five per-child bests, branch over `main` [ranges in ms]:
- Q3: `srgb_plane_u16` **1.010** [main 1,859–1,879; br 1,879–1,895]; `srgb_plane_f32` **1.013** [1,759–1,780; 1,787–1,802]; `mix_plane` **1.002** [1,837–1,862; 1,840–1,855]; `developed_mix` **1.001** [2,853–2,898; 2,858–2,916]; `developed_mix_scratch` **1.005** [2,851–2,924; 2,868–2,906].
- M11: `colour_u16` **0.983** [1,025–1,034; 1,007–1,024]; `colour_u16_threaded` **0.991** [141–143; 139–154]; `mix_plane` **1.021** [990–1,010; 1,017–1,035]; `developed_mix` **0.994** [1,097–1,109; 1,093–1,108]; `developed_mix_scratch` **0.998** [1,098–1,110; 1,093–1,106].
- Pixel 7 Pro: `mix_plane` **1.008** [377–380; 381–386]; `colour_u16` **1.009** [382–389; 384–393]; `colour_u16_threaded` **0.994** [54–55; 54–55].
- Q2 `mix_plane` **1.002** [1,463–1,476; 1,465–1,488].
- Worst 1.021, under 1.04 on all 14 rows; no re-run needed.
- **M11 `mix_plane` reproduces** as a real cost: 1.021 here against the build's 1.028 and the design's 1.013. The ranges do not overlap (main ≤ 1,010, branch ≥ 1,017), so it is about 2 to 3 %, codegen on the unwarped body's mono store, not noise. Under the ceiling.

**Mutants.** Each in a fresh rsync copy of the verify worktree (with V-1 and V-2) in the scratchpad, its own target directory, never in `src/`; tier A with `--no-fail-fast`. All 13 red.
- Build's: 1 (`GREEN_RING_MASK = 2`): 42 tests, including AC1, AC2, V-2. 2 (`rows` always 4): 1 in the full run (the row-count test); V-1 is also red on it, shown separately. 3 (`min(h, S + 7)`): 6, including the AC6 literals and `scratch_len_never_grows`. 4 (emitted `g` from `y − 1`): 45, AC2 and V-2 (AC1 green, as the build said). 4b (frontier at `y + 6`): 82, AC1 and AC2. 5 (band allocates its rows): AC7.
- Mine: v6, slot arithmetic (border reads at `(y + 1) & 3`): 42, AC1, AC2, V-2. v7, the cap at 3 rows: 63. v8, the whole-plane work sized for 3 rows: 66, AC1 and V-2. v9, a `_rows_` edge (bottom halo one row short): 20, V-2 and the threaded and strip equalities. v10, band boundary (band work from the band's rows, not its extent): 40, AC2, V-2, the strip tilings. v11, the scratch formula without `min`: 3, the AC6 literal, `scratch_len_never_grows`, V-1. v12, the scratch formula one row short: 54.

**Deviations of the build, judged.**
1. AC7's warped half without the four warped colour entries, and with a short-reach CA warp: right. The warped colour develop is SPEC-109's (its own test covers it), and its bounds table is not green; the original warp's halo grows with the frame. I checked the short-reach warp still runs the CA step: the largest allocation is the CA ring (2,304 B = 3·(2·2 + 2)·64·2), so `srgb_linear_plane_shifted` is exercised.
2. Mutant 1 as `% 3` is not a defect: accepted; the spec's `& 2` form is red.
3. Mutant 4 not red on AC1: right (shared kernel); 4b covers AC1's text.
4. `check_plane_buffers`/`check_color_buffers` lose the unused size: fine, private.
5. The two moved scratch pins (`ac3_strip_count_and_the_cap_of_t`, the tier-B `Held::scratch`): correct; every value equals the sweep's `12·w`.
- Unlisted changes: none. The diff's ten files are the spec's Outputs plus the two pins in `tests/developed_mix.rs` the build declared.

**Gates at the verify head.** `just test` (corpus), `just fmt-check`, `just lint-ci`, `just doc-check`, `just lint-no-allow`, `just validate`, `just cost-audit`. I did not re-run the 10-minute fuzz or `wasm-check`; CI's wasm32 build and fuzz smokes run on the PR.

### Cost self-report

- **Tokens (total):** see the front matter (a FLOOR before the handback commit)
- **Estimated USD:** see the front matter
- **Duration (minutes):** see the front matter
- **Source of the number:** harness transcript (`6612bbef-1c86-4c14-a3cb-a999087e3aab.jsonl`), deduplicated by `message.id` per `docs/cost-tracking.md`.

### Drift and new artifacts

- **New decisions emitted:** none (`DEC-094` stays proposed until the ship).
- **Deviations from spec:** none by the verify. Its two tests are additions.
- **Follow-up work identified:**
  - The M11 `mix_plane` 2 % cost is real and reproducible. If the developed-mix-cost line reopens, the hoisted form (the design's part 2) was the one that helped the CA bodies; an unwarped-only variant might recover it. Not worth a spec on its own.
  - The build's `ring_row_bounds` note stands (16 B a crop row in the warped colour develop).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. AC6 names the 20 × 3 literal as mutant 2's catcher, but the scratch formula does not read `GreenRing::rows`, so that pairing could never work; the consequence test had to run the mix itself.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. `DEC-094` item 3 implies the ring's cap and the scratch formula's `min(h, 4)` must agree; a line saying so would have pointed at V-1.

3. **If you did this task again, what would you do differently?**
   — Run the mutants with fewer whole-suite builds: thirteen full tier-A runs took about 100 minutes beside the sweep.
