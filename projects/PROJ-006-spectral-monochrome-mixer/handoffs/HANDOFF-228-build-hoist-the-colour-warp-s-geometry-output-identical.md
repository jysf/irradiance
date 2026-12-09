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
  id: HANDOFF-228
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-01
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-114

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 15176854             # REAL combined count — what cost-audit reads
  estimated_usd: 10.43               # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 100
  branch: feat/spec-114-colour-warp-hoist
  pr: https://github.com/jysf/irradiance/pull/423
  completed_at: 2026-12-01               # YYYY-MM-DD
  notes: "A FLOOR measured before the final commit over transcript 6f62581e-e562-4389-be1a-8f59aa25d6f8.jsonl (unique message.ids, all claude-opus-5-5, no subagents): input + cache creation (all 1-hour) + cache read + output, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The PR, the CI watch and the final report are not counted."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-01
---

# HANDOFF-228: Hoist the colour warp's geometry, output-identical

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-114` to `claude-opus-5` (acting as
implementer) for the **build** cycle. The warped colour develop builds `DEC-095` item 1's
`RadialMap` once per call over the `ActiveArea` and samples its three camera planes through
it, instead of calling `source_coord` (a tangential check, the plane constants and a
`hypot`) at every output pixel. Every output byte unchanged (the `DEC-095` item 1
amendment). Build it after SPEC-113 ships, and judge the time ceilings with its rounds.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
  (its Design Notes are binding: output-identical is the gate)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-114-hoist-the-colour-warp-s-geometry-output-identical.md`
  (the measured variants, the acceptance criteria, the failing tests, the rule-clause map
  and the mutants are the contract)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The design probe** (outside the repo, notes folder
  `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/`):
  `spec-114-design-findings.md`; `spec-114-design-prototype.diff.txt` (against `main`
  `bf1a8c1`, switched by `IRR_HOIST` 1 to 4; not lint-clean); `spec-114-design-sweep.rs.txt`
  (the corpus sweep, an example file); `spec-114-design-rounds.sh.txt` and
  `spec-114-design-rounds-output.txt`.

### Decisions that apply

- `DEC-095` item 1 and its amendment (proposed by this design, accepted at ship): the
  hoisted map, now for the colour warp too.
- `DEC-088` item 2 — the warped colour develop's arithmetic (one source per pixel, the
  kernel per plane).
- `DEC-093` — the ring gather and `read_row_bounds` (unchanged).
- `DEC-091` and its items 7 to 9 (SPEC-113) — how AC6 and AC7 are measured.
- `DEC-009` — the panic-free lints.

### Constraints that apply

- `no-panics-on-untrusted-input` — the map and the sample stay total for any geometry
  (`m = 0`, an empty `ActiveArea`, extreme coefficients that make sources NaN or infinite).
- `oracle-must-be-shown-red` — each pre-registered mutant red, with the failing test named.
- `#![forbid(unsafe_code)]`, no new dependency.

### Prior related work

- SPEC-112 (PRs 411 to 415) — `RadialMap`, `radial_plan` and their tests, including the
  extreme-magnitude test its verify added.
- SPEC-108 and SPEC-109 — the threaded warped colour develop and its ring gather, and the
  `MAIN_RING_PINS` that pin it at every orientation and thread count.
- SPEC-113 — the rounds mode for AC7.

### Facts the design probe measured (2026-12-01, this machine)

Mac16,8, M4 Pro, release, scratch worktrees of `main` `bf1a8c1`, load 4.1 to 6.2 (other
sessions' tests were running).

- **Variants on the Q3** (one child per row): `main` `colour_u16` 4,023 / 4,104 ms; variant 1
  (the map once per call, `row(y)` per pixel) 3,262 to 3,320; variants 2 (taps once) and 3
  (plus `row` per output row) 3,402 to 3,450; variant 4 (1 plus the CA column table) 3,263
  to 3,279. Threaded 559 against 470 to 485. All four variants alike: the gain is the
  plane constants and the `hypot`.
- **Five alternating rounds, variant 1 over `main`** (median of the per-child best of 5):
  `colour_u16` / `colour_f32` Q3 0.818 / 0.825, Q2 0.814 / 0.823, SL3 0.822 / 0.831;
  threaded Q3 0.839 / 0.841, Q2 0.834 / 0.838, SL3 0.831 / 0.831; every Leica range
  disjoint from `main`'s. Pixel 7 Pro 0.956 to 1.002 and M11 0.998 / 1.003, ranges
  overlapping (no colour warp runs there). Load 3.2 to 5.9, one spike to 11.9.
- **Corpus sweep, main against variant 1:** 16 DNGs, 256 lines a side, identical (160
  digests, 96 refusals).
- **Peaks:** unchanged to within 1 MB.

### Watch-outs found at design

- **Over the `ActiveArea`, not the plane or the crop.** `warp_sample3` is called with
  `aw, ah` and `ActiveArea` coordinates (crop origin plus crop position). The map must be
  built with the same, and `row` and `source` fed the same coordinates.
- **Before any band.** Build the map in `develop_color_warped` from `radial_plan`, so any
  error it could return comes before `dst` is touched (AC4). For an identity `W` the gather
  keeps copying.
- **No colour-local copy of the constants.** Reuse `RadialMap::new`, `row` and `source`,
  so SPEC-112's bit-for-bit tests cover the colour path's geometry too.
- **Orientations 5 to 8** walk a crop column per output row, so `y` changes every pixel;
  `row(y)` per pixel is what the prototype did and measured. If you cache it, AC3 at
  orientations 5 to 8 is the test that catches a stale row.
- **AC7 is judged on rounds, not one sweep.** One full `just perf-bench` still runs for AC5
  and AC6 and is committed as `reports/perf/spec-114.toml`.
- **Pins first, measure second.** Tier-B tests and the corpus sweep before the rounds.
- The design's rounds (16 rows plus the M11 control, five rounds, both binaries) took about
  34 minutes; the corpus sweep about 6 minutes a side.
- The `-PB` bodies have no licence. Commit only the TOML of scalars and digests.
- Commit-message bodies must be plain prose with no code tokens. The push ruleset rejects
  backticks, arrows and flags; reword rather than retry.

## Expected Deliverables

- The `src/color.rs` and `src/warp.rs` change implementing the `DEC-095` item 1 amendment,
  with the doc text the spec lists moved.
- The failing tests in the spec passing, and each pre-registered mutant shown red by a
  temporary patch (or shown equivalent, with why), the failing test named in the handback.
- `reports/perf/spec-114.toml`: the full `just perf-bench` sweep at the defaults from a
  clean commit of the build branch, exiting 0 against the committed baseline. AC6 from it.
- AC7's rounds: every row's median ratio and both ranges, the children, any slow child, the
  load.
- The corpus sweep's line count and result.
- One `CHANGELOG.md` `[Unreleased]` "Changed" entry.
- `just test` (with the corpus), `just lint-ci`, `just fmt-check`, `just doc-check`,
  `just lint-no-allow`, `just wasm-check`, `just validate`, `just cost-audit` and
  `just decisions-audit` green; the `demosaic` fuzz target for at least 10 minutes. A PR
  against `main` from `feat/spec-114-colour-warp-hoist`, referencing HANDOFF-228, SPEC-114,
  STAGE-041, PROJ-006 and DEC-095.

## Out of Scope

- Sharing the bilinear taps across the three planes, a per-row cache, the CA column table
  in the warped band (measured: no gain), unless AC1 to AC3 hold and AC7 shows a gain.
- `read_row_bounds`, the CA arithmetic, the ring, the band plan, the mono develop and the
  mix.
- Any output change, a public API change, a new dependency, `unsafe`, a CI time gate.
- Replacing `reports/perf/stage-041-baseline.toml`.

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

- **Branch / PR:** `feat/spec-114-colour-warp-hoist`, https://github.com/jysf/irradiance/pull/423
- **Completed at:** 2026-12-01
- **All acceptance criteria met?** Yes, AC1 to AC8, with one pre-registered number broken in
  the single sweep and explained below (AC7's 1.10x sanity bound on three M11 rows).

**The change.** `develop_color_warped` calls `radial_plan(warp, aw, ah)` over the
`ActiveArea` right after `resolve_geometry`, before the band plan and any band; `Map` goes on
`RingStream` as `map: Option<RadialMap>` (`Identity` and `Empty` give `None`: the copy).
`RingStream`'s `warp` and `identity` fields go. The gather's `sample` is
`map.sample3(map.row(y), x, read)`, `row(y)` per pixel (not cached). The new
`RadialMap::sample3` is `source` once, then `bilinear_sample_with` per plane `c = 0, 1, 2`, in
`warp_sample3`'s order. `warp_sample3` is `#[cfg(test)]`; its doc, `read_row_bounds`' doc and
`develop_color_warped`'s doc moved. Since the sample can no longer fail, the gather's
per-pixel `Err` branch and `RingSink`'s `result` field (only ever set from that branch) went
too; no other ring, band-plan or CA change.

**Tests.** `radial_sample3_is_warp_sample3_bit_for_bit` (AC1: 126 warps x 6 planes, three
distinct seeded planes, source by `to_bits`), `radial_sample3_matches_at_extreme_magnitudes`
(AC2: the SPEC-112 verify's 9 sets x 4 centres plus `vanishing-cubic` and `hostile-huge`'s
`kr`; NaN sources reached), `a_cropped_warped_colour_is_main_s_bytes` (AC3, two new fixtures
with a `DefaultCrop` inside the `ActiveArea`, odd sizes, non-zero origins, off-centre optical
centre, one with the CA step; pins computed on `main` 7f0b584 before the change, orientations
1 to 8, T = 1, 2, 3, 8, 64, zero misses; none of the 13 ring fixtures had a crop smaller than
its area), `a_tangential_colour_warp_is_refused_before_any_write` (AC4: `kt0` and `kt1`
separately, T = 1 through the single-thread entries and T = 8, `u16` and `f32`, sentinel
untouched). Both colour tests pass on `main`. `warped_colour_is_main_s_bytes` untouched and
green.

**Mutants** (scratch worktree copy, each reverted in a `finally`; worktree clean after; script
`spec-114-build-mutants.py.txt` in the notes folder). All 9 red, none equivalent:
1. `hypot` to `sqrt` in `RadialMap::new`: red on AC1, AC2 and `hoisted_source_is_source_coord_bit_for_bit`.
2. map over the sensor plane: red on `warped_colour_is_main_s_bytes` and the cropped test.
3. map over the crop: red on `a_cropped_warped_colour_is_main_s_bytes` only (the 13 ring fixtures pass).
4. crop `y` without `crop_origin_y` (4a), crop `x` without `crop_origin_x` (4b): each red on the cropped test only.
5. `dy` by the reciprocal: red on AC1, AC2 and SPEC-112's test.
6. `f` in Horner form: red on AC1, AC2 and SPEC-112's test.
7. `row` cached per output row (the outer step's first `y`): red on `warped_colour_is_main_s_bytes` and the cropped test.
8. the three planes all read at plane 0: red on AC1 and AC2 (SPEC-112's single-plane test passes, as expected).
9. the refusal moved after the bands (the `resolve_colour_warp` check for `W` removed, the map's `radial_plan` run after `run_bands`): red on AC4's sentinel.
The identity-shortcut removal was not run (the spec calls it equivalent).

**AC3 / tier B.** `IRRADIANCE_CORPUS_DIR=... just test`: 1,146 passed, 0 failed, 1 ignored.

**AC5.** The design's sweep, `main` 7f0b584 against d583a08: 256 lines a side over 16 DNGs,
byte-identical (160 digests, 96 refusals). `just perf-bench` at the defaults exited 0 against
the baseline; all 57 applicable rows have the same digest as `spec-112-verify.toml`.

**AC6.** Every applicable row's peak RSS is at most 1.0032x its `spec-112-verify.toml` row
(largest: SL3 `colour_u16_threaded`); the Q3 `colour_u16` 593.1 MB (1.0016x).

**AC7, rounds** (`perf-bench --rounds 5 --against <main 7f0b584's perf-bench> --no-baseline`,
both binaries in equal-length scratch worktrees `main-wt` and `br-wt`, 5 children a binary a
row; median ratio branch / `main`, [branch range] [main range]):
- Q3 `colour_u16` 0.797 [3,193.4 to 3,209.1] [3,987.6 to 4,072.3]; `colour_f32` 0.807 [3,227.7 to 3,352.2] [4,032.7 to 4,155.6]
- Q3 `colour_u16_threaded` 0.822 [451.8 to 481.3] [558.7 to 567.8]; `colour_f32_threaded` 0.809 [463.1 to 479.9] [570.7 to 595.3]
- Q2 `colour_u16` 0.793 [2,473.1 to 2,527.2] [3,113.1 to 3,192.5]; `colour_f32` 0.799 [2,535.9 to 2,595.5] [3,173.0 to 3,214.0]
- Q2 `colour_u16_threaded` 0.815 [365.0 to 368.6] [447.9 to 483.5]; `colour_f32_threaded` 0.821 [374.2 to 389.7] [457.4 to 458.8]
- SL3 `colour_u16` 0.798 [3,229.1 to 3,255.0] [4,047.6 to 4,071.3]; `colour_f32` 0.808 [3,359.1 to 3,438.9] [4,167.9 to 4,287.8]
- SL3 `colour_u16_threaded` 0.802 [428.3 to 430.8] [532.9 to 538.4]; `colour_f32_threaded` 0.809 [441.8 to 452.2] [547.2 to 565.5]
- Pixel 7 Pro `colour_u16` 0.995, `colour_u16_threaded` 1.001, `colour_f32` 0.995, `colour_f32_threaded` 1.011 (ranges overlapping)
- M11 `colour_u16` 0.999, `colour_u16_threaded` 1.000 (ranges overlapping)
Every Leica range disjoint from `main`'s. All rows under their ceilings (0.87x, 0.88x,
1.04x). One slow child: `main`'s Pixel `colour_f32_threaded` in round 4 (1.290x, 70.7 against
54.8 ms), excluded and replaced. No digest mismatch. Load (1-minute) at each row set's start:
7.7, 6.0, 5.1, 11.1, 5.1, 4.1, 4.0, 14.7, 10.6 (other sessions' jobs; none of mine ran).

**AC7, the single sweep's bounds.** Q3 `colour_u16` 3,178.6 ms, 0.811x its
`spec-112-verify.toml` row (bound 0.90x): pass. The 1.10x sanity bound **fails on three M11
rows**: `srgb_plane_f32` 1.167x, `mix_plane` 1.193x, `developed_mix` 1.197x (no other row over
it). The cause is machine load, not the change: the M11 has no warp, so its colour entries do not
touch `RadialMap`; the sweep started at load 4.47 with the 5-minute average at 11.3, and other
sessions' jobs pushed the load to 53 during these runs. Five alternating rounds against `main` on
those rows (load 4.2 to 34 at their starts) give `srgb_plane_f32` 1.005, `mix_plane` 0.997,
`developed_mix` 0.968 and `developed_mix_scratch` 1.002, all ranges overlapping. The bound is
reported, not edited.

**AC8.** `just test` (with the corpus) green, `lint-ci`, `fmt-check`, `doc-check`,
`lint-no-allow`, `wasm-check`, `validate`, `cost-audit`, `decisions-audit` green; `demosaic`
fuzz 631 s, 19,044,569 runs, no crash.

### Cost self-report

- **Tokens (total):** 15,176,854 (a floor; see `notes`)
- **Estimated 10.43:** 10.43
- **Duration (minutes):** 100
- **Source of the number:** the session transcript, deduplicated per `docs/cost-tracking.md`

### Drift and new artifacts

- **New decisions emitted:** none (`DEC-095`'s item 1 amendment was written at design; it is
  accepted at ship).
- **Deviations from spec:**
  - `RingSink`'s `result` field and the gather's per-pixel error branch are removed: the
    sample cannot fail now, so they were dead. `RingStream` loses `warp` and `identity` (the
    map's `None` is the copy).
  - AC4's test runs T = 1 through the single-thread entries.
- **Follow-up work identified:**
  - The 1.10x sanity bound against an earlier sweep's file is fragile when other sessions
    load the machine: three untouched M11 rows broke it here and five rounds cleared them.
    Worth an amendment to how a build judges it (rounds on any row over the bound before
    reporting), as AC7's ceilings already do.
  - `perf-bench` has no way to queue several `--body`/`--entry` sets in one rounds run; the
    build ran nine invocations.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. Mutant 3 needed a fixture the 13 ring pins lack, as the spec predicted; adding
   it as a separate pinned test kept `warped_colour_is_main_s_bytes` untouched.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That the sanity bound is judged on one sweep against a file from another day, with no
   re-run rule, so load alone can break it.

3. **If you did this task again, what would you do differently?**
   — Wait for a longer quiet stretch (the 5-minute load, not the 1-minute) before the single
   sweep.
