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
  id: HANDOFF-230
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 11446938           # REAL combined count — what cost-audit reads
  estimated_usd: 8.46              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 75
  branch: verify/spec-114-colour-warp-hoist
  pr: null
  completed_at: 2026-12-02         # YYYY-MM-DD
  notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript d321ecc5-831c-446c-8ba6-a4ac17a7b897.jsonl (68 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 135 + cache-creation 173,245 (all 1-hour) + cache-read 11,229,063 + output 44,495, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp plus the commit; about 33 minutes of it were the AC7 rounds. The PR and CI wait come after." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-230: Hoist the colour warp's geometry, output-identical

## Delegation Summary

`claude-opus-5` (acting as architect, the PROJ-006 orchestrator) hands `SPEC-114`
to a cold `claude-opus-5-5` session (acting as verifier) for the **`verify`** cycle of the
build in PR 423 (`feat/spec-114-colour-warp-hoist`, HANDOFF-228's handback).

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-114-hoist-the-colour-warp-s-geometry-output-identical.md`, judged as designed (PR 417).
- **Build handback:** `HANDOFF-228` (9 pre-registered mutants, the corpus sweep, the rounds, the M11 sanity-bound signal).
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `DEC-095` item 1 and its amendment (proposed by the design, accepted at ship) — the colour warp samples through `RadialMap`, built once per call over the `ActiveArea`.
- `DEC-088` item 2 — the warped colour develop's arithmetic; `DEC-093` — the ring gather.
- `DEC-091` items 7 to 9 — the rounds that judge AC7.

### Constraints that apply

- `no-panics-on-untrusted-input`, `oracle-must-be-shown-red`.
- The `-PB` Q3, M11 and SL3 carry no licence: no report or pixels from them are committed.

### Prior related work

- `HANDOFF-228` — the build. `PR 423` — https://github.com/jysf/irradiance/pull/423
- `SPEC-112` (PR 413) and `SPEC-113` (PR 419) verifies — the conventions followed here.

## Expected Deliverables

### The verify contract

Review cold, against the spec, not the build's report: the deviation (the removed error
branch and fields), the do-not list, AC1 to AC8 with own evidence, an own probe, own
mutants in a scratch copy, own AC7 rounds against `main` at equal-length paths with the load
recorded, the M11 sanity-bound miss, and the build's cost line. Output exactly ONE of:
✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Any change to `src/` (none was needed), a new baseline, a CI time gate, STAGE-042.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

---

## Handback

### Execution notes

- **Branch / PR:** `verify/spec-114-colour-warp-hoist`, PR_LINK (base `feat/spec-114-colour-warp-hoist`, PR 423)
- **Completed at:** 2026-12-02
- **All acceptance criteria met?** yes, AC1 to AC8, each checked independently. No defect
  found; nothing in `src/` changed on this branch.
- **For `verify`:** ✅ APPROVED (at build head b91a924; this branch adds only this
  handoff and the spec's front matter).

**The deviation (the gather's error branch, `RingSink::result`, `RingStream::warp` and
`identity` removed): sound.** On `main` the only error the gather's `sample` could return was
`warp_sample3` → `source_coord`'s `UnsupportedWarpTangentialTerms` (`kt ≠ 0`). That error is
still raised, earlier: `resolve_colour_warp` refuses a tangential `W` (and, for differing
sets, any tangential set) before `develop_color_warped` runs, as it did on `main`, so the old
branch was dead. `radial_plan` now runs in `develop_color_warped` after `resolve_geometry` and
before `plan_ring_bands` and any band, so whatever it could return lands before any write: its
`NonFiniteWarpCoefficients` is unreachable (`parse_warp_rectilinear` refuses a non-finite
coefficient or centre, and `parse_warp_planes_params` a non-finite later set), its tangential
refusal is unreachable (above), and `is_identity` requires `kt = 0`, so an identity shortcut
cannot mask a tangential `W`. `Empty` maps to the copy, and an empty `ActiveArea` has no
pixel to gather on either side. On `main` a mid-band `Err` would have left `dst` partly
written; the new path cannot fail mid-band at all. My mutant V8 (the plan's error swallowed
into `Empty`) survives every test, which is the evidence that the error is unreachable, not a
gap. The build's AC4 test and its mutant 9 cover the order; both pass on `main` as well (I ran
the build's two new `color.rs` tests in a scratch copy of `origin/main`).

**Do-not list: nothing moved.** The `src/` diff (`git diff origin/main...b91a924`) touches
only `develop_color_warped` (the map, two doc lines), `RingStream` (fields), `stream_ring_band`
and `RingSink::gather_next` (the error plumbing and the `sample` closure), the new
`RadialMap::sample3`, `warp_sample3` under `#[cfg(test)]` with its doc, one word in
`read_row_bounds`' doc, and tests. `source_coord`, `RadialMap::new`/`row`/`source`/`sample`,
`read_row_bounds`' body, `plan_ring_bands`, the ring, the CA step (`CaColumns::Computed`), the
mono develop, the mix, `resolve_colour_warp` and `DEVELOP_VERSION` (`"8"`) are untouched.
`origin/main` is now c990452, whose only change since the branch base 7f0b584 is STAGE-042's
framing docs (no `src`, `tests`, `examples` or `Cargo.toml`).

**AC1, AC2.** `radial_sample3_is_warp_sample3_bit_for_bit` and
`radial_sample3_matches_at_extreme_magnitudes` pass and compare every pixel's source by
`to_bits` (NaN with NaN) and the three values against `warp_sample3` on three distinct planes;
the extreme sets match the spec's list plus `vanishing-cubic` and `hostile-huge`. Red under my
V1 (planes permuted), V4 (kernel dims swapped), V6 (the `m = 0` shortcut removed) and the
build's mutants 1 (re-run by me).
**AC3.** `just test` with the corpus (`IRRADIANCE_CORPUS_DIR` set, no extra flag): **1,146
passed, 0 failed, 1 ignored**, exit 0; `warped_colour_is_main_s_bytes`,
`warped_colour_runs_the_ring_and_never_misses`, `tests/colour_warp.rs`,
`tests/colour_ring_alloc.rs` and the corpus pins among them. The build's new
`MAIN_CROPPED_PINS` were confirmed as `main`'s bytes by running
`a_cropped_warped_colour_is_main_s_bytes` against `origin/main`'s code: it passes there.
**AC4.** `a_tangential_colour_warp_is_refused_before_any_write` passes (T = 1 and 8, `u16` and
`f32`, sentinel intact); the build's mutant 9, re-run by me, is red on it.
**AC5, the corpus sweep, re-run by me.** The design's sweep binary in two scratch worktrees,
`origin/main` c990452 and the build head b91a924: **256 lines a side over 16 DNGs, every line
identical** (160 digests, 96 refusals).
**AC6.** Not re-measured as a full sweep. In the rounds below, each row's highest peak over
its children, branch over `main`, is 0.998x to 1.006x on all 26 rows timed (single-thread rows
identical to 0.1 MB; the largest gap is SL3 `colour_u16_threaded`, 607.3 against 603.6 MB,
where a threaded peak varies with scheduling), consistent with the build's ≤ 1.0032x against
`spec-112-verify.toml`.
**AC8.** `just lint-ci`, `fmt-check`, `doc-check`, `lint-no-allow`, `wasm-check`, `validate`,
`decisions-audit`, `cost-audit` all exit 0 on this branch; `decisions-audit --changed`: DEC-095
governs `src/color.rs` and the amendment covers the change. Fuzz not re-run (the build ran
`demosaic` 631 s, 19.0M runs, no crash; no parser changed).

**My own probe (not the build's): 400 randomised warped colour develops, `main` against the
branch.** A scratch-only `#[cfg(test)]` function (`spec-114-verify-probe.rs.txt` in the notes
folder), appended to `color.rs` in a scratch copy of each tree: random plane 8 to 77 a side,
random `ActiveArea` (every tenth case 1 × 1, where the map's `m = 0`, plus 1-wide and 2-high
areas), random CFA phase (RGGB, BGGR, GRBG, GBRG, so non-Leica layouts), `W` with N = 1 or 3
sets, `kr` in wide ranges and the optical centre in [−0.3, 1.3]², a `DefaultCrop` inside the
area two cases in three, orientation 1 to 8, T from 1 to 64; each line holds the threaded
`u16` and `f32` digests, the single-thread result, and the error if any. **400 lines a side,
identical** (380 developed, 20 `UnsupportedWarpFold` refusals on both).

**Mutants (scratch worktree only, each reverted in a `finally`; the tree clean after).**
Re-run from the build's set: 1 (`hypot` → `sqrt`), 3 (map over the crop), 4a (row with the
crop `y`), 7 (row cached per output row), 9 (refusal after the bands): **all red**, on the
tests the build named; 3, 4a and 7 also red on my probe. My own, not pre-registered:
- V1 planes permuted in `sample3` (`2 − c`): red (AC1, AC2, ring pins, probe 380/400).
- V2 identity copy planes permuted: red (`warped_colour_is_main_s_bytes` via `tall-identity`).
- V3 map built `ah × aw`: red (ring pins, cropped pins, probe 331/400).
- V4 kernel dims swapped in `sample3`: red (AC1, AC2, ring pins, probe 306/400).
- V5 `x` and `y` swapped at the sample: red (ring pins, probe 339/400).
- V6 `RadialMap::source`'s `m = 0` shortcut removed: red on AC1, AC2 and SPEC-112's
  `hoisted_source_is_source_coord_bit_for_bit` and my probe (the 41 cases with a 1 × 1 area),
  but **green on every colour pin**: no colour-path pin has a one-pixel `ActiveArea`. The unit
  tests catch it, so not a survivor; noted as a fixture gap (follow-up F-1).
- V7 identity `W` sampled through the map: survives everything, as the spec predicted
  (equivalent; time only).
- V8 the plan's error swallowed: survives, equivalent (unreachable error, above).
- V9 an empty area given a map: survives, equivalent (no pixel).
No surviving non-equivalent mutant. Outputs: `spec-114-verify-mutants-output.txt`.

**AC7, my own rounds.** `just perf-bench --rounds 5 --against <main's perf-bench>
--no-baseline --body … --entry …`, main's binary built in a scratch worktree pinned at
`origin/main` c990452 (code identical to 7f0b584), copied once and never rebuilt; both
binaries started through the harness's equal-length links (SPEC-113's rule). Started only
after the 1-minute load fell below 6 (it was 28 from other sessions' builds); none of my own
jobs ran during the rounds. 5 children per binary per row, ratio = branch median / main
median, ranges in ms (branch; main):
- Q3 `colour_u16` **0.774** (3,111.7–3,228.1; 3,917.9–4,346.3), disjoint.
- Q3 `colour_f32` **0.798** (3,216.6–3,254.5; 4,028.2–4,058.4), disjoint; one slow `main`
  child (round 1, 1.398x, during a load spike of 28.8 from other sessions), replaced and
  excluded by the harness.
- Q3 `colour_u16_threaded` **0.809** (448.9–466.4; 554.0–559.9), disjoint.
- Q3 `colour_f32_threaded` **0.810** (463.8–467.7; 571.7–578.2), disjoint.
- Q2 `colour_u16` **0.791** (2,459.2–2,578.4; 3,084.5–3,229.2), disjoint.
- Q2 `colour_f32` **0.811** (2,520.4–2,654.6; 3,173.3–3,298.1), disjoint.
- Q2 `colour_u16_threaded` **0.815** (365.9–426.4; 452.0–468.3), disjoint.
- Q2 `colour_f32_threaded` **0.816** (373.8–394.1; 457.9–480.1), disjoint.
- SL3 `colour_u16` **0.805** (3,215.8–3,307.8; 4,025.2–4,122.6), disjoint.
- SL3 `colour_f32` **0.802** (3,316.9–3,405.0; 4,134.4–4,198.5), disjoint.
- SL3 `colour_u16_threaded` **0.802** (430.2–434.4; 537.0–543.4), disjoint.
- SL3 `colour_f32_threaded` **0.805** (441.8–450.0; 550.5–554.6), disjoint.
- Pixel 7 Pro `colour_u16` 0.997, `colour_f32` 0.996, `colour_u16_threaded` 0.995,
  `colour_f32_threaded` 0.993; ranges overlapping (e.g. 381.3–384.9; 381.6–387.3).
- M11 `colour_u16` 1.001, `colour_u16_threaded` 0.999 (and, not pre-registered,
  `colour_f32` 0.996, `colour_f32_threaded` 0.997); ranges overlapping.
Every Leica single-thread row ≤ 0.87x (0.774 to 0.811), every threaded row ≤ 0.88x (0.802 to
0.816), every guard row ≤ 1.04x (0.993 to 1.001). No row needed the five extra rounds. Every
digest equal across all children of both binaries; every run exit 0. Load (1-minute) 1.8 to
7.8 throughout, apart from one spike to 28.8 in the Q3 run's third minute (other sessions);
Q2 2.4 to 7.8 (a few minutes above 6), SL3 1.8 to 7.8, Pixel 2.7 to 3.3, M11 2.0 to 3.9. The
Q3 and SL3 single-thread ratios sit 2 to 4 % below the design's (0.818 to 0.831): the same
direction and disjoint either way, and inside the ceilings.

**The M11 sanity-bound miss: confirmed as load, not the change.** The three rows the build's
single sweep put over 1.10x of `spec-112-verify.toml`, in five rounds against `main` at load
2.0 to 3.1: `srgb_plane_f32` **1.002**, `mix_plane` **1.000**, `developed_mix` **1.001**
(and `developed_mix_scratch` 0.999), ranges overlapping. Against `spec-112-verify.toml` my
branch medians are 939.9 / 938.3 ms (1.002x), 1,018.7 / 1,012.4 (1.006x), 1,077.4 / 1,069.5
(1.007x): well inside 1.10x on a quiet machine. None of these rows runs the colour warp. The
pre-registered bound is unchanged; the build's reported miss stands as reported, with this
as its cause. The Q3 `colour_u16` sanity bound (≤ 0.90x of 3,920 ms) holds in my rounds:
3,115.9 ms, 0.795x.

**The build's cost line: measured, not estimated.** I re-summed transcript
`6f62581e-e562-4389-be1a-8f59aa25d6f8.jsonl` (93 unique message.ids, all claude-opus-5-5, no
subagents): the running total reaches exactly **15,176,854** tokens at 04:04:39Z, 23 s
before the handback commit b91a924; the whole transcript is 17,526,918 ($11.83) with the PR,
CI watch and report after it. So the build's 15,176,854 / $10.43 is a real floor, as its
notes say.

### Cost self-report

- **Tokens (total):** 11,446,938 (a floor, measured before the commit)
- **Estimated USD:** 8.46
- **Duration (minutes):** 75
- **Source of the number:** this session's transcript (`d321ecc5-831c-446c-8ba6-a4ac17a7b897.jsonl`), unique message.ids.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verify. The build's deviation is judged sound above.
- **Follow-up work identified:**
  - F-1 (follow-up, not blocking): no colour-path pin has a one-pixel `ActiveArea`, so
    removing `RadialMap::source`'s `m = 0` shortcut leaves every colour pin green (the
    `RadialMap` unit tests and my probe catch it). A 1 × 1 and a 1-wide ring fixture would
    close it at the colour level.
  - F-2 (signal, agrees with the build): the 1.10x single-sweep sanity bound should be judged
    by rounds against `main` for any row over it before it is reported; three rows that fail
    it under load read 1.000 to 1.002 in rounds.
  - F-3 (tooling, agrees with the build): `perf-bench` takes one `--body`/`--entry` pair per
    run; the verify needed eight invocations for its rows.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. AC6 asks for the build's full sweep, so the verify's peak check is only the
   per-row peaks the rounds print.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The spec's rule-clause map named every path the deviation touched.

3. **If you did this task again, what would you do differently?**
   — Gate the rounds on the 5-minute load as well; the 1-minute gate let the Q3 run start into
   a spike from another session's builds (one slow child, handled by the harness).
