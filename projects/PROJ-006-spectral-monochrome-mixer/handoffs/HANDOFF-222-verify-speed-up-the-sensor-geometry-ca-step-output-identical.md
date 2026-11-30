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
  id: HANDOFF-222
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-11-30
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-110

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
  tokens_total: 24511248               # REAL combined count — what cost-audit reads
  estimated_usd: 16.94              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 111
  branch: verify/spec-110-ca-step
  pr: 403
  completed_at: 2026-11-30               # YYYY-MM-DD
  notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript 99ef0286-b808-46db-aedd-df589cafb3f0.jsonl (113 unique message.ids, all claude-opus-5-5, no subagents): input 242 + cache-creation 267,264 (all 1-hour) + cache-read 24,156,242 + output 87,500, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp at measurement. The commit, PR and CI wait come after."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-11-30
---

# HANDOFF-222: Speed up the sensor-geometry CA step, output-identical

## Delegation Summary

`claude-opus-5` (acting as architect, the PROJ-006 orchestrator) hands `SPEC-110` to a
cold `claude-opus-5-5` session (acting as verifier) for the **`verify`** cycle of the
build in PR 402 (`feat/spec-110-ca-step`, HANDOFF-221's handback).

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-110-speed-up-the-sensor-geometry-ca-step-output-identical.md`, judged as designed (PR 401).
- **Build handback:** `HANDOFF-221` (eight mutants, the sweep, six deviations, the open `mix_plane` gap).
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `DEC-087` items 3 and 4 — the rule the CA step keeps and the delay ring it amends.
- `DEC-091` — the measurement rule the ceilings are written against.
- `DEC-092`, `DEC-093` — the warped colour band that shares `CaDelay`.
- `DEC-024` — the bilinear kernel the warp and the CA step share.
- `DEC-088` item 3 — the developed mix's allocation-free scratch.

### Constraints that apply

- `no-panics-on-untrusted-input`, `oracle-must-be-shown-red`.
- The `-PB` Q3, M11 and SL3 carry no licence: only digests and timings may be committed.

### Prior related work

- `HANDOFF-221` — the build.
- `PR 402` — https://github.com/jysf/irradiance/pull/402

## Expected Deliverables

### The verify contract

You are **not** the agent that implemented this. Review it cold.

- Every acceptance criterion clause by clause, the operation order against `main`, the
  disassembly claim, the shared kernel, bit-identity on the corpus, adversarial fixtures,
  mutants, the nine target rows with their spread, and the `mix_plane` gap.
- Fix what you find with tests on `verify/spec-110-ca-step`, and open the verify PR
  against the build branch.
- Output exactly ONE of: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Threading the sensor-geometry planes, the two-pass row, a new baseline.
- PROJ-007 and PROJ-008 files.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.**

---

## Handback

### Execution notes

- **Branch / PR:** `verify/spec-110-ca-step`, PR 403 (https://github.com/jysf/irradiance/pull/403) against `feat/spec-110-ca-step`
- **Completed at:** 2026-11-30
- **All acceptance criteria met?** Yes, at the verify head. At the build head AC6 is not reliably met for SL3 `mix_plane` (below); the verify's change V-1 fixes that.
- **For `verify`:** ✅ APPROVED at the verify head, with V-1 (a performance change, output-identical) made on the verify branch.

**V-1, the `mix_plane` gap: found and closed (commit d5c5750).**
- The cause is the ring reader's tap index (`RingRows::sample`): `row.saturating_add(x.saturating_mul(3)).saturating_add(c)`, four times a plane per pixel. The prototype indexed with plain arithmetic. It is not the `push` cursor and not the column table: `mix_plane` already gets the table (it runs `srgb_linear_plane_shifted` with `store_mono`).
- Probe, each a scratch copy timed back to back by `perf-bench --body/--entry`, best of 5, Q3 `mix_plane` / SL3 `mix_plane` / Q3 `srgb_plane_u16`:
  - build as is: 2,080–2,120 / 2,144–2,182 / 1,913–1,945 ms;
  - plus the prototype's `push` cursor: 2,107–2,129 / 2,167–2,193 / 1,940–1,968 ms (no gain);
  - plus plain (wrapping) tap index: 1,796–1,824 / 1,862–1,885 / 1,816–1,846 ms;
  - the design's prototype itself: 1,870–1,905 / 1,926–1,953 / 1,898–1,917 ms;
  - `main` 7218de4: 2,779–2,796 / 2,473–2,508 / 2,356–2,390 ms.
- Exact forms that keep an overflow check per tap (checked `u64`, `u128`, a `min(len)` on the handle, a saturating `+ c`) recover only a third to two thirds of the gap: the mixed store leaves no slack for any per-tap check.
- The fix: `finish` checks once per row that every handle `RingRows::row` can return is below `2^63` (`R > 0` and `R·stride ≤ 2^63 − 1`; any ring that exists passes). If so it reads through `RingTaps`, which forms `handle + 3·x + c` in `u64` without saturation; that sum cannot wrap for `c ≤ 2`, and `c > 2` goes to the saturating reader. A sum past `usize` on a 32-bit target is past the ring and reads 0, as the saturated index did. Otherwise `finish` reads through today's `RingRows`. So every tap reads the same sample as before.
- Tests: `verify_ring_taps_read_what_ring_rows_reads` (handles from 0 to `2^63 − 1` including past the ring, columns up to `u32::MAX`, planes 0 to `usize::MAX`, `row` bounded by `(R − 1)·stride`, `handles_fit` false for `R = 0` and an unaddressable stride). Corpus sweep, full `just test` and `perf-bench` repeated after the change (below).
- objdump of the new `finish` for `store_u16` and `store_mono`: two copies of the loop (fast and fallback), each with no `fmadd`/`fmsub`, no `udiv`/`sdiv`; the `bl`s are only to `ring_row_cold`; the `fdiv`s are the per-row `dy` and the column fallback.

**V-2, adversarial fixtures added (commit e0e0a59).**
- `verify_ca_fast_path_hostile_magnitudes` (AC1 by bits, table on and off): an overflowing red ratio (`k` NaN at most pixels, asserted), a subnormal ratio, a negative ratio, `kr1 = 1e-300`, a centre off the frame `(2.5, −1.5)`, the Q3 area with centres `(0.13, 0.87)` and `(1, 0)`, `1 × 65,535`, `65,535 × 1`, an odd `3 × 7` at `(1, 2)`, and an origin 8 below `u32::MAX` (taps saturate). All equal by bits on the build's code.
- `verify_spec_110_odd_active_area_off_centre_matches_the_reference` (AC3 bytes): a 45 × 37 `ActiveArea` at `(1, 0)`, centre `(0.13, 0.87)` and `(1, 1)`, all six entries and the rows forms at strips 1, 3, 7. Passes on `main` (below).

**Operation order (read against `main` 7218de4).**
- `row`, `column`, `interval`, `ratio_at`, `source`, `taps`, `bilinear_lerp`, `bilinear_round` are `value`/`ratio`/`bilinear_sample_with`'s statements operand for operand: `dx = (fx − cx)/m`, `σ = dx·dx + dy·dy` with the column term left, `k = t0 + (t1 − t0)·frac`, `sx = cx + k·fxc`, the three lerps and `(v + 0.5).floor().clamp(..)`. No reciprocal, no `mul_add`, no reassociation.
- Ring indices: `RingWindow::ring_row` returns `r mod R` (window or cold path); the own-row triple and each tap index equal `slot`'s `((r mod R)·w + x)·3 + c` including the `0` past the ring.
- The warp: `bilinear_sample_with` is the two halves with the same four reads; the mono warp (`apply_warp_into`) and the colour warp (`warp_sample3`) call it unchanged.

**Bit-identity.**
- `main` pinned in a separate worktree (7218de4) with this branch's `tests/plane_warp.rs`: `just test` with the corpus, 1,095 passed, 0 failed, so the AC3 fixtures and V-2's byte fixture hold `main`'s bytes.
- Own corpus sweep, `main` vs branch, all 16 DNGs: the three planes; the three rows forms at strips of 37, 1,024 and 7 and three seeded irregular tilings (steps up to 64, 700 and 2,000); single-row strips over the first and last 24 rows; `colour_u16`, `colour_f32`, `colour_u16` at T = 3 and 8, `colour_f32` at T = 5; `develop_into` (mono warp on the Q2 Monochrom); `developed_mix`, `developed_mix_scratch` and `scratch_len`; plus `apply_warp_into` on a 613 × 419 noise plane with seven warps (Leica-like, off-centre, vanishing cubic, one ulp, tiny, large, corner centre) at five sizes. 547 lines, identical at the build head (0004227) and again at the verify head (d5c5750). The Q3 lines carry SPEC-099's pins.
- `just test` with the corpus at the verify head: 1,101 passed, 0 failed.
- `just perf-bench` at d5c5750: exit 0 against the committed baseline (every digest), 535 s; recorded as `reports/perf/spec-110-verify.toml`. Also exit 0 at the build head (561 s).

**Mutants.** Each in a scratch copy of the crate, never in `src/`.
- The build's eight: all red (7 in the build's form, cold path replaced by `lo_slot`: red only in `ca_ring_row_by_window_equals_the_modulo`, as the build said). With the cold path kept, `k < 2H` survives: equivalent (the cold path computes the same row).
- Mine, all red: reciprocal `dy`; window wrap `v > R`; `inside` forced true; `active_column` `<=`; the ring read dropping `c`; `v01` from the wrong tap; `j` capped at `T`; `row1` from `y0`; the kernel's `x1` past the edge; the own row off by one; the row's `inside` with `<=`; `RingTaps` dropping `c`; `RingTaps` with `2·x`; `handles_fit` always true.
- Survivors, all equivalent: `handles_fit` always false and its bound loosened (both read the same samples, only slower), plane 2 sent to the fallback.

**The nine rows** (best of 5 each; ceiling 0.88×; Mac16,8 M4 Pro).
- Verify head, full perf-bench: Q2 1,504 / 1,422 / 1,478 ms (0.80 / 0.80 / 0.78×); Q3 1,853 / 1,751 / 1,831 (0.79 / 0.78 / 0.76×); SL3 1,916 / 1,816 / 1,895 (0.79 / 0.79 / 0.77×). Peaks 1.00×. No other row above 1.02× time or 1.00× peak.
- Repeat runs at the verify head: `mix_plane` Q2 1,460–1,478, Q3 1,820–1,869, SL3 1,888–1,968 ms over five to seven runs (0.76–0.80×); srgb rows outside the slow mode below 1,492–1,507 (Q2 u16), 1,750–1,804 (Q3 f32), 1,815–1,877 (SL3 f32).
- Build head, seven to twelve runs a row: SL3 `mix_plane` 2,141–2,197 ms against its 2,172 ceiling, over it in 5 of 12 runs; Q3 `mix_plane` 2,077–2,137 (ceiling 2,115, over in 3 of 12); Q2 `mix_plane` 1,650–1,688 (ceiling 1,676, over in 2 of 7). The build's 0.87–0.88× is real and sits on the ceiling.
- Machine: not quiet. The user's Safari and WebKit held 0.5 to 1 core and load ran 2.8–5.4 (8.5 while the sweep and mutants overlapped; no timing was taken then). About one child in five ran 25–35 % slow as a whole process (e.g. Q2 `srgb_plane_u16` 1,907–1,937 against 1,496–1,507 a minute later, same binary), on both the build's binaries and the verify's; none reproduced back to back. These are reported, not dropped, and are not counted against the code.

**Deviations of the build, judged.**
1. Steep-red AC1 geometry: right, and needed (mutant 2b is caught only there).
2. Mutant 7 red only in the unit test: right; the halo's widening leaves rows `y ± H` unread.
3. `CaSamples` trait: right; it is what lets AC1 run the production `resample`.
4. Ring test in `src/color.rs`: fine.
5. `contains` test-only: fine.
6. CHANGELOG range: now 0.76× to 0.80× after V-1.
- Unlisted changes in the diff: none beyond the spec's file list (`src/color.rs`, `src/warp.rs`, `tests/plane_warp.rs`, CHANGELOG, the perf TOML, spec and handoff).

### Cost self-report

- **Tokens (total):** see the front matter (FLOOR, before the PR and CI wait)
- **Estimated USD:** see the front matter
- **Duration (minutes):** see the front matter
- **Source of the number:** the session transcript, per docs/cost-tracking.md "Measuring a cycle"

### Drift and new artifacts

- **New decisions emitted:** none. For ship: DEC-087 item 4's amendment line should add that the ring's taps are indexed without saturation when the handles provably fit, with the saturating reader as fallback.
- **Deviations from spec:**
  - V-1 adds a second ring reader (`RingTaps`) and splits `finish`'s loop into `finish_row`, generic over the reader. Not in the design; same operations, same samples.
  - `reports/perf/spec-110-verify.toml` added beside the build's `spec-110.toml`.
- **Follow-up work identified:**
  - A note for STAGE-041: saturating index arithmetic in a per-pixel gather costs about a tenth of the plane's time on the M4; a once-per-row bound check is cheaper.
  - The perf harness could flag a child whose 5 runs are all far above the row's other runs (the slow-process mode seen here).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The prototype diff mixed three changes (`push` cursor, table in the shift, plain indexing). The design named the first two as dropped but not the third, which was the one that mattered.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That a single-row best-of-5 on this laptop can land in a 25–35 % slow mode; a ceiling with a 9 ms margin cannot be judged from one sweep.

3. **If you did this task again, what would you do differently?**
   — Time each prototype change separately against the build first; the cause showed up in the first round of probes.
