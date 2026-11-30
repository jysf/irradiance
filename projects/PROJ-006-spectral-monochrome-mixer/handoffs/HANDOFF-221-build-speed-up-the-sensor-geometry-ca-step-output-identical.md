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
  id: HANDOFF-221
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 26849135           # REAL combined count — what cost-audit reads
  estimated_usd: 18.30             # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 140
  branch: feat/spec-110-ca-step
  pr: PR_NUMBER
  completed_at: 2026-11-30         # YYYY-MM-DD
  notes: "FLOOR measured live before the PR over transcript 20afa9c5-f83f-407d-af61-38286cdb390f.jsonl (116 unique message.ids, all claude-opus-5-5, no subagents): input 231 + cache-creation 256,074 (all 1-hour) + cache-read 26,493,150 + output 99,680, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The PR and CI watch are not counted; the ship re-sums."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-221: Speed up the sensor-geometry CA step, output-identical

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-110` to `claude-opus-5` (acting as
implementer) for the **build** cycle: the sensor-geometry CA step (`DEC-087` items 3 and 4)
computes the same floating-point operations in the same order with less repeated work
(per-row and per-column geometry, one σ for red and blue, an inlined bilinear over ring rows
found without division), every output byte unchanged, measured against the SPEC-107
baseline.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
  (its Design Notes are binding: output-identical is the gate)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-110-speed-up-the-sensor-geometry-ca-step-output-identical.md`
  ("Which changes keep every byte", "The design", the acceptance criteria, the failing tests
  and the eight mutants are the contract)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The design probe** (outside the repo, notes folder
  `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/`):
  `spec-110-design-findings.md`, the prototype as two diffs against `main` `b236929`
  (`spec-110-design-prototype-warp.diff.txt`, `spec-110-design-prototype-color.diff.txt`;
  not lint-clean, with temporary switches and a column table built for every caller, which
  the design does not keep), the corpus sweep binary `spec-110-design-sweep.rs.txt`, the
  threading probe `spec-110-design-threads.rs.txt`, and the standalone loop
  `spec-110-design-micro.rs.txt`.

### Decisions that apply

- `DEC-087` — item 3 is the rule, kept operation for operation; item 4, the delay ring, gets
  an amendment line at ship (the spec's "The design" is its text). No new DEC: the rule, the
  ring's size and every output are unchanged, so this is an implementation note on item 4.
- `DEC-024` — the bilinear kernel; `bilinear_sample_with` stays the one kernel the warp and
  the CA step share, now through two helpers it calls.
- `DEC-088` item 3 — the borrowed ring and the developed mix's allocation-free scratch: the
  developed mix lends no column table and computes the values per pixel.
- `DEC-093` — the warped colour band's `CaDelay`, its allocation guard, and its stable-root
  lesson (fixtures at ill-conditioned coefficients).
- `DEC-091` — the measurement rule; AC6 to AC8 are against named baseline rows.
- `DEC-009` — the panic-free lints: checked or saturating arithmetic, no indexing.

### Constraints that apply

- `no-panics-on-untrusted-input` — the window arithmetic and the cold path must be total for
  any `H` (including a capped `H = ah`) and any row.
- `oracle-must-be-shown-red` — each of the eight mutants red, with the failing test named.
- `no-new-top-level-deps-without-decision`, `#![forbid(unsafe_code)]` — none.

### Prior related work

- SPEC-099 (PRs 372 to 375) — the CA step, `CaDelay`, the reference
  `tests/support/ca_reference.rs` and the plane pins; its verify (HANDOFF-211) first split the
  time and closed FU-8.
- SPEC-109 (PRs 397 to 400) — the warped colour band that also drives `CaDelay`, and its
  `colour_ring_alloc.rs` guard.
- SPEC-107 — `just perf-bench` and `reports/perf/stage-041-baseline.toml`.

### Facts the design probe measured (2026-11-30, this machine)

Mac16,8, M4 Pro, release, `perf-bench` best of 5 (3 where stated), `main` `b236929`.

- **Split of the Q3 `srgb_plane_u16`** (2,330 ms): 953 ms with no CA step, +151 ms for the
  ring passing rows through, +1,226 ms for the resample.
- **Profile:** `CaDelay::finish` and callees 61 % of the entry; `ChromaticShift::value`, out
  of line and called twice a pixel, 72 % of that. Eight `checked_rem` divisions a pixel in
  the tap reads, one for the triple, three in `push`.
- **Prototype, every digest unchanged** (the three Q3 plane pins after each step):
  Q3 `srgb_plane_u16` 2,330 (main), 2,273 (row hoist, shared σ, windowed ring rows),
  2,101 (bilinear inlined), 2,020 (taps and blend split, cold modulo, planes unrolled), 1,902
  ms (column table). Full `perf-bench` on the last: the nine target rows 0.78× to 0.84× of
  the baseline, peaks 1.00×, every other row 0.93× to 1.04×, exit 0.
- **The sweep:** 16 DNGs × 17 entries and tilings, 272 lines, `main` against the prototype, identical.
- **Threading** (public `_rows_` forms on eight scoped threads, not built): Q3 `srgb_linear_plane_into` 2,396 ms whole against 318 ms in eight strips (0.13×), `mono_mix_plane_into` 2,413 against 340 ms (0.14×); M11 956 against 140 ms (0.15×). Every tiled digest equals the whole plane's.

### Watch-outs found at design

- **Inlining is the win, and it is fragile.** The same arithmetic ran at 2,020 ms as an
  `#[inline(always)]` method and 2,334 ms as a closure the compiler kept out of line. Write
  the per-pixel path as `#[inline(always)]` functions taking plain arguments. Check with
  `objdump -d` that the `CaDelay::finish` instance for `srgb_linear_plane_shifted` with
  `store_u16` has no `bl` and no `udiv` in its per-pixel loop. Report what you found.
- **The compiler made the window test branchless** in the first prototype: it computed
  `r % R` for every tap and selected. The modulo must sit in a `#[cold]` `#[inline(never)]`
  function so the common path has no division.
- **Copy statements, do not rewrite them.** `dx = (fx − cx) / m`, not `fx·(1/m) − …`;
  `σ = dx·dx + dy·dy` with the column term first; `k = t0 + (t1 − t0)·frac`; the blend's
  three lerps as they are. No `mul_add`, no reassociation, no new compiler flag.
- **AC1 is the real guard.** A one-ulp change moves a `u16` code with probability about
  `10^-8` a sample, so no tier-A byte test sees a reordering; the Q3 pins and the sweep do,
  but only locally. AC1 compares the intermediates by `to_bits()` against today's `value`,
  kept verbatim as the reference. Write it first, on `main`'s statements, and watch it fail
  to compile, then pass.
- **Who lends the column table.** Only `srgb_linear_plane_shifted` and
  `srgb_linear_plane_rows_shifted`. The developed mix's strips and the warped colour band
  lend none (their allocation tests and `scratch_len` must not move).
- **Pins first, measure second.** Run the tier-B tests and the main-versus-branch sweep
  before the perf sweep; a faster wrong answer is not a result.
- The full `just perf-bench` sweep takes about 12 minutes and the main-versus-branch sweep
  about 4 minutes a side (240 s on `main`, 212 s on the prototype). Run both in the background on a
  quiet machine and say in the handback what else was running (`mediaanalysisd`,
  `spindump`).
- The `-PB` bodies have no licence. Commit only the TOML of scalars and digests.
- Commit-message bodies must be plain prose with no code tokens. The push ruleset rejects
  backticks, arrows and flags; reword rather than retry.

## Expected Deliverables

- The `src/warp.rs` and `src/color.rs` change implementing the design, with the doc text the
  spec lists moved.
- The failing tests in the spec passing (AC1's bit comparison, AC2's extreme fixtures, the
  window and kernel-split tests, AC3's new `tests/plane_warp.rs` fixtures), and each of the
  eight pre-registered mutants shown red by a temporary patch, with the failing test named in
  the handback.
- `reports/perf/spec-110.toml`: the full `just perf-bench` sweep at the defaults from a clean
  commit of the build branch, exiting 0 against the committed baseline. The main-versus-branch
  corpus sweep's line count and result.
- In the handback: the nine AC6 rows (time as ms and ratio), AC7's peaks, AC8 rows outside
  their band if any, what `objdump` showed, and the sweep's wall time.
- One `CHANGELOG.md` `[Unreleased]` line.
- `just test` (with the corpus), `just lint-ci`, `just fmt-check`, `just doc-check`,
  `just lint-no-allow`, `just wasm-check`, `just validate` and `just cost-audit` green, and the
  warp fuzz target for at least 10 minutes. A PR against `main` from `feat/spec-110-ca-step`,
  referencing HANDOFF-221, SPEC-110, STAGE-041, PROJ-006 and DEC-087.

## Out of Scope

- A threaded form of the sensor-geometry planes (a STAGE-041 candidate line).
- The green ring for any caller (SPEC-109 FU-1).
- A two-pass or vectorised row; the column table in the developed mix or the colour band.
- Changing the ring's `2H + 2` rows, `H`, `ca_ring_len` or `scratch_len`.
- Any output change, a public API change, a new dependency, `unsafe`, or a CI time gate.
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

- **Branch / PR:** `feat/spec-110-ca-step`, PR PR_NUMBER (https://github.com/jysf/irradiance/pull/PR_NUMBER)
- **Completed at:** 2026-11-30
- **All acceptance criteria met?** Yes. AC6 to AC8 are met against every pre-registered bound, though the three `mix_plane` rows sit close to theirs (below).

**Order of work, as the prompt asked.**
- Commit 13e7534 added AC3's four `tests/plane_warp.rs` cases (vanishing cubic, one-ulp red, `ActiveArea` offset by (3, 2), the window edge with the centre on the top row) through all six entries and the rows forms at strips of 1, 3 and 7.
- They pass on `main` at 7218de4. There, run in a scratch worktree of `main`, `just test` with the corpus passed 1,094 tests, so every tier-A and tier-B pin was green on `main` before any change.
- AC1's and AC2's tests call `ChromaticShift::resample` and the split kernel, which do not exist on `main`, so they cannot compile there.

**The change (commit 7dc46ec).**
- `src/warp.rs`: `bilinear_sample_with` is `bilinear_taps`, four reads, then `bilinear_blend` (`bilinear_lerp` then `bilinear_round`), with the same statements in the same order.
- `ChromaticShift` gains `row` (per row: `inside`, `fy − cy`, `dy·dy`), `column` and `column_table` (per column: `fx − cx`, `dx·dx`), `interval` (σ, `u`, `j`, `u − j`, once a pixel for both planes), `ratio_at`, `source` and `taps`.
- `resample` and `resample_plane` are the per-pixel path, `#[inline(always)]`. They read through a small `CaSamples` trait rather than a closure, so the test can drive the same code the ring does.
- `value` and `ratio` are kept verbatim as `#[cfg(test)]` references, and so is `contains`, which only the tests now use.
- `src/color.rs`: `CaDelay::finish` computes the row once and calls `resample` per pixel. `RingRows` implements `CaSamples` over the ring, and `RingWindow` gives `r mod R` by offset in `y − H ..= y + H`. `ring_row_cold` (`#[cold]`, `#[inline(never)]`) does the modulo for `lo` once a row and for any read outside the window.
- `CaDelay::new` takes `Option<&[CaColumn]>`. Only `srgb_linear_plane_shifted` and `srgb_linear_plane_rows_shifted` lend a table. The developed mix and the warped colour band pass `None`. `push`, `flush`, `scratch_len`, `ca_ring_len` and `H` are untouched.

**objdump (AC "inlining is the win").**
- I disassembled the `CaDelay::finish` instance for `srgb_linear_plane_shifted` with `store_u16`, and the `store_mono` one, in the release sweep and perf-bench binaries.
- The only `bl` target is `ring_row_cold`: once in the row setup (the window's `lo mod R`) and five times in out-of-line blocks, the cold path of the four tap rows and the pixel's own row.
- There is no `udiv`/`sdiv`, no `fmadd`/`fmsub`, and no call to `value`, the kernel or the store.
- The two `fdiv`s are the per-row `dy` and the column fallback when no table is lent.

**Bit-identity.**
- AC1 `ca_fast_path_equals_value_bit_for_bit` compares, with the column table and without, `k`, `sx`, `sy`, the four taps, `tx`, `ty` and the unrounded blend by `to_bits()`, and the `u16`, against `value_b236929`. That is `value`, `ratio` and the kernel copied verbatim from b236929. It also checks `value` itself.
- It covers the Q2 (8392 × 5632), Q3 and SL3 (9536 × 6344) sets and sizes at 70 rows each, every column. It also covers the 48 × 40 sets, whole and offset by (3, 2), only red, only blue, and a steep ratio (below).
- AC2 `ca_fast_path_extreme_coefficients` covers every fixture in the spec's list.
- The node search found `(11, 2, 1)`: an 11 × 11 area with σ = 0.5 exactly, so `j = 2048`, `frac = 0`. The rim search found the corner of a 5 × 2 area, where σ = 1.0 exactly, `j = T − 1`, `frac = 1`. No square up to 64 rounds its corner σ to exactly 1.
- The capped halo is asserted at `H = 8`.
- `ca_ring_row_by_window_equals_the_modulo` covers H = 0, 1, 3, 7 and 20 (capped), every `r` in `y − H − 2 ..= y + H + 2`, and a saturated window.
- `bilinear_split_equals_the_kernel` runs a seeded million points plus 24 × 24 special pairs (`NaN`, `±∞`, `-0.0`, integers, `x.5`, the far edges, subnormal-scale) on a 7 × 5 plane with `u16::MAX` samples.
- AC3: the new fixtures and every existing tier-A test pass.
- AC4, tier B with the corpus: `ac7_the_opcode_files_are_ca_corrected` and `ac7_the_opcode_files_develop` pass with every pin unchanged. That includes SPEC-099's Q3 plane pins `0xc6f6_7381_a8b9_4593`, `0xaf64_a2b4_e74a_ef07` and `0x9732_9ab8_1317_c5ec`.
- AC5: the design's sweep binary ran over all 16 DNGs under the corpus, `main` 7218de4 against this branch. That is 272 lines, identical. Wall time was 255 s on `main` and 213 s on the branch.
- `perf-bench` exited 0 against the committed baseline, so every digest matches.
- AC9: SPEC-109's ring pins in `src/color.rs`, `colour_ring_alloc.rs`, `develop_scratch_alloc.rs` (`ac5_the_ca_mix_allocates_nothing_with_scratch`, `..._once_without`) and the refusal tests pass unchanged. `DEVELOP_VERSION` is `"8"` and `MONO_MIX_VERSION` is `"1"`.
- Full `just test` with the corpus: 1,098 passed, 0 failed, 1 ignored.

**Perf: `just perf-bench` at the defaults from 7dc46ec, exit 0, 567 s sweep wall.**
- Machine state: another session's debug `MonoApp` (an Xcode build outside this repo) held one core at about 100 % throughout. I left it running, as it was not mine. `mediaanalysisd` and `spindump` were not running. Load was 2.7 at the start and 4.4 at the end.
- Q2 `srgb_plane_u16`: 1,538.0 ms (0.82x; ceiling 1,646), peak 566.6 MB (1.00x).
- Q2 `srgb_plane_f32`: 1,486.3 ms (0.83x; ceiling 1,569), peak 851.2 MB (1.00x).
- Q2 `mix_plane`: 1,666.5 ms (0.87x; ceiling 1,676), peak 376.9 MB (1.00x).
- Q3 `srgb_plane_u16`: 1,928.9 ms (0.82x; ceiling 2,070), peak 700.3 MB (1.00x).
- Q3 `srgb_plane_f32`: 1,863.1 ms (0.83x; ceiling 1,982), peak 1,063.2 MB (1.00x).
- Q3 `mix_plane`: 2,098.8 ms (0.87x; ceiling 2,115), peak 458.2 MB (1.00x).
- SL3 `srgb_plane_u16`: 1,994.2 ms (0.83x; ceiling 2,126), peak 687.9 MB (1.00x).
- SL3 `srgb_plane_f32`: 1,930.4 ms (0.84x; ceiling 2,034), peak 1,050.9 MB (1.00x).
- SL3 `mix_plane`: 2,163.0 ms (0.88x; ceiling 2,172), peak 445.9 MB (1.00x).
- AC8: no other row is outside 1.10x time or 1.02x peak. The highest is the Pixel `colour_u16` at 1.07x.
- The warped `developed_mix` and `developed_mix_scratch` rows run 0.91x to 0.93x, with no table lent. The warped `colour_*` rows run 0.93x to 0.98x single-thread; the threaded ones carry SPEC-108's gains.
- **The `mix_plane` rows gain less than the prototype's 0.78x.** I re-ran them back to back against `main`, twice, at five runs each:
  - Q3: 2,102 and 2,100 ms against `main`'s 2,421 and 2,392.
  - SL3: 2,163 and 2,165 ms against 2,485 and 2,453.
  - So 0.87x to 0.88x is real, not noise.
- The `store_mono` instance of `finish` has the same shape as the `store_u16` one: the same calls, no division, about the same spills.
- A `sample` profile puts about 18 % more samples in the folded `finish` for `mix_plane` than for `srgb_plane_u16`. The `u16` and `f32` rows match the prototype (0.81x to 0.84x).
- I did not find the cause. The prototype's measured diff also carried a cursor in `push` and lent the table to every caller, which the design dropped; either may explain the difference.

**Mutants.** Each ran in a scratch copy of the crate with its own target directory, applied and restored by a script, so none could be left in `src/`.
1. `dx = fxc * (1.0 / m)`: red, `ca_fast_path_equals_value_bit_for_bit` (Q2, `k`).
2. Fused ratio, both forms. `t0.mul_add(1.0 - frac, t1 * frac)`: red, `ca_fast_path_equals_value_bit_for_bit` (Q2). `(t1 - t0).mul_add(frac, t0)`: survived every geometry the spec named, then red on the added "steep red" geometry (deviation 1).
3. `sx = k.mul_add(fxc, cx)`: red, `ca_fast_path_equals_value_bit_for_bit`.
4. Blend `v00 + (v10 - v00) * tx`: red, `bilinear_split_equals_the_kernel`.
5. σ as `dyy + dxx` with `dxx` from column `ax + 1`: red, `ca_fast_path_equals_value_bit_for_bit` (Q2, `k`).
6. Table built with `fx = ax + left`: red, `ca_fast_path_equals_value_bit_for_bit` (the offset 48 × 40, table on) and `spec_110_offset_active_area_and_window_edge_match_the_reference` (bytes).
7. Window `k < 2H` with the cold path replaced by `lo_slot`: red, `ca_ring_row_by_window_equals_the_modulo`. It is **not** red in AC3's window-edge fixture (deviation 2).
8. Blue on red's table (sharing `k`): red, `ca_fast_path_equals_value_bit_for_bit` (Q2, blue's `k`).

**Gates.** All of these pass:
- `just test` with the corpus.
- `just lint-ci`, `just lint-no-allow`, `just fmt-check`, `just doc-check` and `just wasm-check`.
- `just semver-check` ("no semver update required").
- `just validate` and `just cost-audit`.
- `just fuzz-warp 600`: 17,687,914 runs in 601 s, no crash.

CI is on the PR.

### Cost self-report

- **Tokens (total):** 26,849,135 (FLOOR, live, before the PR and CI watch)
- **Estimated USD:** 18.30
- **Duration (minutes):** 140
- **Source of the number:** the session transcript, per docs/cost-tracking.md "Measuring a cycle" (unique message.id, max output, no subagents)

### Drift and new artifacts

- **New decisions emitted:** none. `DEC-087` item 4 gets its amendment line at ship, as designed.
- **Deviations from spec:**
  1. **A ninth AC1 geometry, "steep red".** It is 512 × 512, red `[1.1, 1e6, 0, 0]`.
     - Mutant 2 in the `(t1 − t0).mul_add(frac, t0)` form survived the Leica geometries. There, a table step is about 1e-6 of `t0`, so fused and unfused ratios differ only at rare rounding ties.
     - With `t0 = 1` exactly, adding `t0` after rounding the product is exact, so a fused ratio cannot differ at all.
     - Near the centre of this geometry, `(t1 − t0)·frac` is hundreds of times a full-mantissa `t0`, and the fused form is red there.
     - The spec's other fused form is red on the Q2.
  2. **Mutant 7 is red only in the unit test.** AC3's window-edge fixture cannot see it.
     - The halo `H = ⌈B⌉ + 1` keeps every real tap strictly inside the window: `y0 ≥ y − H + 1` and `y1 ≤ y + H` only when `B` is an exact integer.
     - So rows `y ± H` are never read, the same "one-row widening leaves the edge row unread" that SPEC-109's verify found.
  3. **The per-pixel path reads through a `CaSamples` trait.** The spec offered a "`#[cfg(test)]` trace of the resample, or recompute with today's statements". This does both: the test drives the production `resample` through a test `CaSamples` whose `#[cfg(test)]` `trace` records each plane's intermediates, and compares them with a verbatim recomputation.
     - A trait method, monomorphised, is not a closure. objdump shows it fully inlined.
     - So mutants placed in `resample` itself (5, 8) are caught. A mirror of `CaDelay`'s code in the test could not catch them.
  4. **`ca_ring_row_by_window_equals_the_modulo` lives in `src/color.rs`'s tests**, next to `RingWindow`, not `src/warp.rs`'s.
  5. **`ChromaticShift::contains` is now `#[cfg(test)]`**: `finish` uses `row().inside` and `active_column` instead. Its unit test is kept.
  6. **The CHANGELOG line says 0.82× to 0.88×**, the measured range, not "about 0.8×".
- **Follow-up work identified:**
  - The `mix_plane` rows reach 0.87x to 0.88x where the prototype reached 0.78x. A short probe could test whether the `push` cursor or something specific to the mono store explains it. I'd treat it as a candidate note, not a new spec, unless onyx's viewport needs the mix plane faster.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The pre-registered mutant 2 named "Q3 geometry" as its catching fixture. In the `(t1 − t0).mul_add(frac, t0)` form it cannot fail there, because the table steps are too small against `t0`. Finding that out and building a fixture that exposes it took a round. The prototype diff in the notes also still carried the `push` cursor the design dropped, which makes its 0.78x `mix_plane` figure hard to compare.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That a test which compiles the crate at runtime (`ifd_guard_red_proof`) runs inside `just test`. My first `main` baseline was tripped by editing `src/` while it ran, so I re-ran it in a separate worktree. Worth one line in the build prompt template for "pin on main first".

3. **If you did this task again, what would you do differently?**
   — Run the mutants against the AC1 test before trusting the fixture list. Ulp-level mutants need a fixture where the operands the mutant reorders have comparable magnitudes, and that should be designed, not assumed from "real" geometries.
