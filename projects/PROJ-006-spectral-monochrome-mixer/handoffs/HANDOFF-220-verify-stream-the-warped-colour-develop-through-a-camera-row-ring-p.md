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
  id: HANDOFF-220
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-11-29
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-109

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
  tokens_total: 19485838           # REAL combined count — what cost-audit reads
  estimated_usd: 14.21             # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 47
  branch: verify/spec-109-camera-ring
  pr: null
  completed_at: 2026-11-29         # YYYY-MM-DD
  notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript c09b217e-fea8-408b-bdf0-9b0c790c6282.jsonl (91 unique message.ids, all claude-opus-5-5, no subagents): input 184 + cache-creation 254,329 (all 1-hour) + cache-read 19,147,766 + output 83,559, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp at measurement. The commit, PR and CI wait come after."
  synced_at: 2026-11-29
---

# HANDOFF-220: Stream the warped colour develop through a camera-row ring per band, output-identical

## Delegation Summary

`claude-opus-5` (acting as architect, the PROJ-006 orchestrator) hands `SPEC-109` to a
cold `claude-opus-5-5` session (acting as verifier) for the **`verify`** cycle of the
build in PR 398 (`feat/spec-109-camera-ring`, HANDOFF-219's handback).

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-109-stream-the-warped-colour-develop-through-a-camera-row-ring-p.md`, judged as designed (PR 397).
- **Build handback:** `HANDOFF-219` (eight mutants, the sweep, four deviations).
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `DEC-093` (proposed) — the band driver, the rings, the row bound and the hostile cap.
- `DEC-092` — the threading invariance, the CA halo `H` and the band edges it keeps.
- `DEC-088` item 2 — the warped colour develop the ring replaces the buffer of.
- `DEC-087` item 4, `DEC-044`, `DEC-042` — the CA rows form, the band traversal, the fused kernel.
- `DEC-091` — the measurement rule the targets are written against.

### Constraints that apply

- `no-panics-on-untrusted-input` — the bound, plan and ring arithmetic are checked or saturating.
- `no-new-top-level-deps-without-decision`, `no-copyleft-dependencies` — none added.
- The `-PB` Q3, M11 and SL3 carry no licence: only digests and timings may be committed.

### Prior related work

- `HANDOFF-219` — the build.
- `PR 398` — https://github.com/jysf/irradiance/pull/398

## Expected Deliverables

### The verify contract

You are **not** the agent that implemented this. Review it cold.

- Every acceptance criterion and DEC-093 item, clause by clause; the correctness of the
  row bound under adversarial warps; thread-safety of the carving; bit-identity on the
  corpus at many thread counts; the perf targets; mutants; the build's deviations, the
  halo at multiple bands in particular.
- Fix what you find with tests on `verify/spec-109-camera-ring`, and open the verify PR
  against the build branch.
- Output exactly ONE of: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Any optimisation beyond SPEC-109, the green ring for other callers (FU-1), a new baseline.
- PROJ-007 and PROJ-008 files.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `verify/spec-109-camera-ring` against `feat/spec-109-camera-ring` (PR in the session report).
- **Completed at:** 2026-11-29
- **All acceptance criteria met?** Yes, once this branch is merged into the build. The build as handed over did not meet AC2's intent for every valid `W` (finding V-1).
- **For `verify`:** ✅ APPROVED at `1e2de39`, with the fix below. Merge the verify branch into the build before the build goes to main.

**Findings.**

- **V-1, ship-blocking, fixed (`c3d7ddd`).** `read_row_bounds` found the critical points of `f'(u)` with the textbook quadratic formula.
  - When `kr3` is tiny beside `kr2`, the formula cancels: `kr = [1, −0.5, 1, 1e-16]` puts the root `u = 1/4` at `0`. A fitted quadratic carrying float noise in `kr3` looks like this.
  - The breakpoint is then dropped, the bound misses rows the warp reads, and the ring reads them as `0`.
  - End to end on a 96 × 80 sensor with `kr = [1, −2, 2, 1e-16]`: 1,104 misses at T = 1, the bytes differ from main's, and they change with the thread count. On 160 × 120 there were 24,756 misses.
  - Fixed with the stable form (`q = −(b + sign(b)·√disc) / 2`, roots `q / a` and `c / q`).
  - Held by:
    - `row_bounds_hold_with_a_vanishing_cubic_term` (warp, 2000 × 1500);
    - `a_vanishing_cubic_term_never_misses` (colour; two fixtures, with and without the CA step, all orientations, T = 1, 2, 4, 7, 64);
    - the two fixtures added to `MAIN_RING_PINS`, with pins computed on main `ed02a01`.
  - Re-applying the textbook form (mutant V6) is red in all three.
- **V-2, gap, fixed (`d760452`).** The CA halo was no longer pinned at interior band edges.
  - `narrow` runs one band, as the build said.
  - The bound's one-row widening leaves each window's edge row unread, so `H − 1` and `H − 2` are both equivalent now. `DEC-092` had only `H − 1`.
  - New fixture `edge-centre-ca`: the optical centre is on the top row, so the CA reach is near `B` at the lower bands' interior edges. Pinned on main.
  - `the_ca_halo_holds_at_interior_band_edges`: T = 4 and 8 run that many bands, with no misses and main's bytes.
  - Red against `H − 3` everywhere (V18), `H − 3` at interior edges only (V19) and no halo at interior edges (V20).
- **V-3, gap, fixed (`d760452`).** The hostile cap's halving was unpinned. Every n > 1 overflowed on the existing hostile fixtures, so a cap that stepped down by one (V17) survived.
  - New fixture `capped` (`f = 1 − 0.1u`, `A_h = 100`), pinned on main.
  - `the_hostile_cap_halves_to_the_first_count_that_fits`: T = 8 and 7 run 4 bands, 6 runs 3, 5 and 3 run uncapped. V17 is now red.
- **V-4, coverage, added (`47a7134`).** `the_ring_never_misses_on_a_seeded_sweep` runs 48 seeded sensors:
  - odd and off-centre `ActiveArea`s, one to three rows tall;
  - centres inside and outside the frame;
  - barrel, pincushion, fold, two-critical-point and vanishing-cubic sets, with and without the CA step;
  - a random orientation each, at T = 1, 2, 3, 5, 7 and 22.
  - It asserts zero misses and thread-invariant bytes; at least 20 cases must run several bands (28 do).
  - `row_bounds_contain_every_read_of_a_seeded_sweep` runs 3,000 brute-force bound cases, with coefficients from `1e-18` to `1e6`.

**Clause by clause (DEC-093).**

- **Item 1.** The candidates are the crop's ends, `cx` and the `f'` roots, each with floor and ceil ±1. They are evaluated with `source_coord`, which the gather uses too. A non-finite value or a tangential `W` falls back to the whole frame.
  - The mathematical argument holds: `u ≤ 1` in-plane, and `sy` is monotone between breakpoints.
  - The only flaw was the cancellation in V-1.
  - Suffix-min and prefix-max are as specified.
- **Item 2.** `band_count` and `band_edge` are as specified. The cap halves while `n > 1` and the sum exceeds `A_h`.
- **Item 3.** Carving is `split_at_mut_checked` only. Orientations 1 to 4 take whole rows, flipped for 3 and 4. Orientations 5 to 8 take one column segment per output row, reversed for 6 and 7. I re-derived the forward and backward steps per orientation against `output_coords_from_crop`. There is no `unsafe` (only the test allocator's `unsafe impl`, the existing pattern) and no shared mutable state; `misses` is a per-band `Cell`.
- **Item 4.** The ring holds `[arrived − R + 1, arrived]`. The gather runs synchronously when a row completes, and the read window is clamped to those rows, so a stale slot is a miss, never a wrong value.
- **Item 5.** Every tier-A test asserts zero misses.
- **The green ring.** `GreenRows` is a type parameter; `GreenPlane` is today's indexing, and every other caller passes it.
- **Unchanged.** `DEVELOP_VERSION` stays `"8"`. No `pub` item changed. The scratch-form alloc binaries pass.

**Bit-identity.**

- Throwaway main (`ed02a01`) versus branch (`c3d7ddd`) sweep:
  - 10 colour DNGs;
  - `u16` and `f32`, single and threaded at T = 1, 2, 3, 4, 5, 7, 8, 13, 15 (one above the 14 cores), 16, 20 and 64;
  - 266 lines, identical.
- Main's `MAIN_RING_PINS` reproduced independently in a main worktree.
- `just test` with the corpus: 1,092 passed, 0 failed, including `ac7_the_opcode_files_develop` (AC3).

**Perf (`just perf-bench` at the defaults, `d760452`, exit 0, 605 s, 22:45 to 22:55 EST).**

- Machine: M4 Pro, 14 cores. No other build or test running; mediaanalysisd idle. WindowServer about 0.5 core, Safari about 0.3. Load 4.5 at the start, 2.7 at the end.
- Q2 `colour_u16` 3,517 ms (1.01x), 478.1 MB (0.57x); `colour_f32` 3,570 ms (1.04x), 758.6 MB (0.67x).
- Q2 threaded: `u16` 501.2 ms (bound 526), 526.6 MB (0.62x); `f32` 517.7 ms (bound 531), 809.4 MB (0.72x).
- Q3 `colour_u16` 4,463 ms (1.04x), 592.1 MB (0.56x); `colour_f32` 4,437 ms (1.01x), 954.0 MB (0.67x).
- Q3 threaded: `u16` 618.8 ms (bound 669), 660.0 MB (0.62x); `f32` 632.0 ms (bound 662), 1,021.8 MB (0.72x).
- SL3 `colour_u16` 4,540 ms (1.05x), 568.7 MB (0.54x); `colour_f32` 4,623 ms (1.05x), 930.6 MB (0.66x).
- SL3 threaded: `u16` 585.6 ms (bound 692), 602.6 MB (0.57x); `f32` 604.5 ms (bound 682), 964.4 MB (0.68x).
- AC8: all 57 other rows are within 10 % time and 2 % peak. The build's M11 and Pixel outliers did not recur.
- The sweep ran on `d760452`, after V-1's source fix; V-2 to V-4 are tests only.

**Mutants (35, each in a scratch copy with its own target dir).**

- **The build's eight:** all red.
  - 1 (critical points), 2 (no widening, via the exact-bound hostile test), 3 late, 3 two early, 4 (ring one short), 5 (orientation 6 as 5), 6 (no CA halo), 7 (green ring three rows), 8 (no cap).
  - 3 one early is also red now, via the vanishing-cubic pins.
- **Mine, red:** V4 (only `floor(cx)`), V5 (no bilinear next row), V6 (textbook roots), V7 (one root), V8 (tile bound skips its last row), V9 (ring index off by one), V10 (read window one short), V11 (green border index offset), V12 (orientation 3 as 1), V13 (orientation 7 as 8), V14 (band order not reversed), V15 (orientation 5 carved untransposed), V17 (cap minus one), V18, V19, V20.
- **Survived, equivalent:**
  - V1 (`H − 1`) and V2 (`H − 2`): the spare row of `H = ⌈B⌉ + 1` plus the widening.
  - V3 (the ±1 outer `around` columns): the integer extremes of a function monotone between breakpoints lie at the breakpoint's floor or ceil; the outer columns are margin.
  - V16 (`<` for `≤` in the cap): differs only at an exact tie, and then only makes the cap stricter.

**The build's deviations, judged.**

- The cap collapses small planes to one band: accepted. It follows from the rule as written. V-2 and V-3 restore the multi-band pins.
- The integration pins live in their own files: accepted.
- The hostile fixtures were substituted: accepted. `kr = 0` does not trigger the cap, as the build showed.
- The walk test was removed with its walkers: accepted. The carving test and V12 to V15 cover it.

**Diff hygiene.** The file list matches the spec's Outputs. `src/develop.rs` loses only the two now-unused walkers and their test. `tests/leica_colour.rs` is unchanged, as allowed.

**Gates.** `just test` (corpus), `lint-ci`, `lint-no-allow`, `fmt-check`, `doc-check` and `wasm-check` pass. `validate` was run at the advance.

### Cost self-report

- **Tokens (total):** 19,485,838 (FLOOR, before the handback commit)
- **Estimated USD:** 14.21
- **Duration (minutes):** 47
- **Source of the number:** the session transcript, per docs/cost-tracking.md "Measuring a cycle" (unique message.id, max output, no subagents)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none in the code beyond V-1's fix, which makes item 1 hold as written.
- **Follow-up work identified:**
  - For the ship, in DEC-093: say that the one-row widening makes the `H − 1` and `H − 2` halo, the "one early" gather and the no-widening mutants equivalent in bytes; that the slope roots use the stable form; and that the hostile cap folds small planes to one band.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Which halo mutant is the distinguishing one now. With the widening, `H − 2` is equivalent, so pinning "a short halo at several bands" needs `H − 3` and a CA reach near `B` at an interior window edge, which a centred optical centre never gives.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — Floating-point robustness of the bound. Item 1 argues monotonicity exactly but says nothing about how the breakpoints are computed; the textbook root formula was the hole.

3. **If you did this task again, what would you do differently?**
   — Freeze the tree before starting the mutant runner. It copies the live worktree, so two mutants hit a half-edited test and had to be re-run.
