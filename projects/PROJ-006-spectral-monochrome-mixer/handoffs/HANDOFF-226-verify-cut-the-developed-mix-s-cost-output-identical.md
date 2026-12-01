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
  id: HANDOFF-226
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-01
  status: completed                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-112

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
  tokens_total: 22580131               # REAL combined count — what cost-audit reads
  estimated_usd: 15.38              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 110
  branch: verify/spec-112-developed-mix-cost
  pr: null
  completed_at: 2026-12-01               # YYYY-MM-DD
  notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript 79a81a61-2fa6-421e-8b52-fed8550f0b02.jsonl (102 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 208 + cache-creation 258,067 (all 1-hour) + cache-read 22,255,192 + output 66,664, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp at measurement. The commit, PR and CI wait come after."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-01
---

# HANDOFF-226: Cut the developed mix's cost, output-identical

## Delegation Summary

`claude-opus-5` (acting as architect, the PROJ-006 orchestrator) hands `SPEC-112` to a
cold `claude-opus-5-5` session (acting as verifier) for the **`verify`** cycle of the
build in PR 412 (`feat/spec-112-developed-mix-cost`, HANDOFF-225's handback).

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-112-cut-the-developed-mix-s-cost-output-identical.md`, judged as designed (PR 411).
- **Build handback:** `HANDOFF-225` (ten mutants, the sweep, the AC4 deviation, the moved `HELD` pins).
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `DEC-095` (proposed) — the four changes this spec builds and the new scratch.
- `DEC-084` items 5 and 6, `DEC-088` items 3 and 4, `DEC-094` item 4 — what it amends.
- `DEC-060` §2 — exact scratch, the scratch path allocates nothing.
- `DEC-043`, `DEC-044` — the crop scatter, bands tile.
- `DEC-091` — the measurement rule the ceilings are written against.

### Constraints that apply

- `no-panics-on-untrusted-input`, `oracle-must-be-shown-red`.
- The `-PB` Q3, M11 and SL3 carry no licence: only digests, sizes and timings may be committed; no CI test may need them.

### Prior related work

- `HANDOFF-225` — the build.
- `PR 412` — https://github.com/jysf/irradiance/pull/412

## Expected Deliverables

### The verify contract

You are **not** the agent that implemented this. Review it cold.

- Every acceptance criterion and `DEC-095` item; the AC4 deviation (does the per-row
  one-band count pin "no strip re-reads, only the band's extent read", and is it red on
  `main`); the moved tier-B `HELD` pins.
- Bit identity on a main-versus-branch corpus sweep; `scratch_len` changes only as AC6
  says; versions unchanged; the public `scratch_len` docs.
- Edge cases: tiny and odd `ActiveArea`s, every orientation and crop through the framed
  warp, rim rows, `warp_alpha` 0, 1 and fractional, bodies with and without a CA step,
  extreme-magnitude warp coefficients, the column table near and past 65,535 columns.
- Own mutants, crash-safe in a scratch copy, the `hypot`-to-`sqrt` one included.
- Five alternating time rounds against AC11's ceilings; AC10's peaks; all gates; the
  `develop` and `demosaic` fuzz targets 600 s each.
- Fix what you find with tests on the verify branch; open the verify PR against the
  build branch. Output exactly ONE of: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- A threaded developed mix, the mono develop's fused warp and gather, hoisting
  `warp_sample3`, the warp's per-column table, a new baseline.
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

- **Branch / PR:** `verify/spec-112-developed-mix-cost`, PR 413 (https://github.com/jysf/irradiance/pull/413) against `feat/spec-112-developed-mix-cost` (PR 412)
- **Completed at:** 2026-12-01
- **All acceptance criteria met?** Yes, AC1 to AC12, re-checked independently at the build head c686780.
- **For `verify`:** ✅ APPROVED (at b8ec15b; `src/` there differs from the build head only in tests and two public doc lines). No defect in the shipped code. Two test gaps found and closed (V-1, V-2), plus edge-case coverage (V-3) and a tier-B literal pin (V-4).

**V-1, the framed warp's guards and identity case were untested (commit daf13d2).**
- My mutants v9 (the step guards swapped, so a one-wide crop walks rows by 0) and v10 (an identity warp returns without the gather) passed every build test: AC3 uses one 23 × 17 area, crops at least 9 wide and tall, and three non-identity warps.
- `verify_framed_warp_on_tiny_areas_every_crop_and_extreme_warps` (`src/develop.rs`): `ActiveArea`s 1–4 × 1–4, 1 × 7, 7 × 1, 5 × 2; every crop origin and size inside each (1-wide, 1-tall, rim rows and columns); all eight orientations; ten warps including the identity, a centre outside the plane, a negative scale and extreme magnitudes. 40,080 cases, each equal to the warp then the gather. Red under v9 and v10.

**V-2, AC4 could not see a CA band halo one row short (commit b8ec15b).**
- My v15 (the CA band's top developed row `start − (H − 1)`) passed every build test, AC4's count test included. AC4's starts give an odd `start − H` (600 − 63) or clamp at 0, and the band's top is rounded down to even, so one row less changes nothing there. The output did not move either: `H` is a bound, and no fixture's true reach is that tight.
- `verify_the_ca_band_develops_h_rows_each_side_at_every_parity` (`src/color.rs`): 17 consecutive starts past `H` (both parities) × 4 ends; each band's per-row normaliser calls equal one traversal of exactly `start − H .. end + H`. Red under v15 and under a bottom-side twin (v22), which AC4 itself also catches.

**V-3, edge cases (commit daf13d2).**
- `verify_extreme_magnitude_warps_match_the_per_pixel_oracle` (`src/warp.rs`), signal `closed-form-numeric-needs-extreme-magnitude-fixtures`: `kr` up to `f64::MAX`, `1e300`, `1e-300`, `MIN_POSITIVE`, subnormal, zero and negative; centres up to `±1e300`; AC1's planes. The hoisted source equals `source_coord` (NaN where it is NaN; the fixture asserts some source is NaN), the sample equals `bilinear_sample`, and `apply_warp_into` equals the per-pixel oracle.
- `verify_the_column_table_past_u16_widths_and_reads_its_words` (`src/color.rs`): `ActiveArea` widths 65,534 to 65,537 and 70,001. The table has no `u16` range limit: each column is an `f64` in four words, indexed in `usize`. Every column near both ends and a stride through the middle decode exactly. A table one word short computes its last column. A poisoned cell decodes to the poison, so the words really are read. This catches v13, a decode that always falls back to the computation (output-identical, perf only).
- `verify_the_mix_reads_columns_past_u16_widths`: a 65,542 × 10 plane with the CA step and an offset `ActiveArea` through `develop_with_scratch_into` on garbage scratch, equal to `mono_mix_plane_into` at every `ActiveArea` pixel.
- `verify_the_mix_on_tiny_active_areas`: `ActiveArea`s 1–5 × 1–5 at three origins with the CA step, both entries, equal to `mono_mix_plane_into`. The CA step runs on all 72 non-1 × 1 cases.
- On a 32-bit target `ax·4` cannot wrap to a valid index: a table that long cannot be sized (`scratch_len` refuses first).

**V-4, the held Leicas' scratch as literals (commit 5ba62dc).** The build moved `tests/leica_colour.rs` to a formula that derives `R` from the same function at `warp_alpha` 0. `verify_the_developed_mix_scratch_literals_on_the_held_leicas` (tier B, skipped by name when absent) pins AC6's numbers: Q2 47,600,576 / 336,832; Q3 and SL3 60,877,824 / 381,440; M11 114,432 / 114,432. It reads sizes only, never pixels. Doc: the public `scratch_len` and `DevelopOptions::mono_mix` sizing lines said "strip scratch". They now say "band scratch", and one overlong doc line is rewrapped.

**AC4 deviation, judged.** The literal "`w ×` rows" count cannot hold: the band kernel reads neighbours, so one traversal reads a raw row many times. The build's test compares per-row counts with one `develop_rows_banded_in` pass over the band's own extent, and asserts that exactly that extent is read. That pins the AC's intent: no strip re-reads, only the band's extent. It is red on `main`: I restored 512-row strips in a scratch copy and the per-row vectors differ at 0..1100. With V-2 it also pins the CA halo at both parities. Accepted.

**`HELD` pins (tier B).** Pixel 3a 24,385,536 to 12,241,152 and Pixel 7 Pro 22,701,936 to 11,397,552. Both are exactly `2A/2 + T`, where `T` is the file's own `warp_alpha` 0 value (48,384, 46,584), and the sweep measured the same numbers. The test still pins exact literals, and the relation to the mono develop is `mono / 2 + T` (an equality). Not loosened.

**Clause by clause (`DEC-095`).**
- Item 1: `RadialMap` keeps `source_coord`'s statements: `m` by `hypot`, `fx − cx` once (same bits), `r2` column term first, `f` not Horner, the `m == 0` early return. `radial_plan` keeps the order: finite, identity, empty plane, then `kt`. `apply_warp_into`'s signature and errors are unchanged; the mono develop's `run_passes` only calls it.
- Item 2: `warp_framed_into` walks crop rows in `ActiveArea` order with the per-row geometry once per row, writes through the `CropScatter`-style affine map, and refuses before any write. There is no `A2` and no gather call on the mix path.
- Item 3: `mix_strips_with` and `mix_strips_shifted` run one band each; `MIX_STRIP_ROWS` is gone.
- Item 4: `C = 4·aw` in scratch, written before the band and read through `CaColumns::Words`. `tests/develop_scratch_alloc.rs` passes unchanged.
- Versions: `DEVELOP_VERSION` "8", `MONO_MIX_VERSION` "1". No `Cargo.toml` change, no `unsafe`, no new public item.

**Bit identity (AC7, AC8).**
- `main` cdb8192 and the build head c686780 were pinned in their own scratch worktrees with their own `target/`.
- My sweep is the design's binary extended with a third weight set (1/4, 1, 1/4, on files under 30 MP) and `warp_alpha` 0.999. Over 16 DNGs it gives 2,836 lines a side. All 1,248 digest lines and 588 refusal lines are identical.
- 172 of 1,000 `SCRATCHLEN` lines differ, each checked against the formula:
  - 160 shrink with an applied warp. On each, the new value minus its own `warp_alpha` 0 value is `A`, and the old value is `A + max(A, T + R)`. By file: Pixel 3a and 7 Pro 32 each, the Q2 Monochroms 48, Q2/Q3/SL3 16 each.
  - 12 grow at `warp_alpha` 0, on the Q2/Q3/SL3 only, by exactly `4·aw` (33,568 = 4·8,392; 38,144 = 4·9,536).
  - M11 unchanged. Same values as AC6.
- `just test` with the corpus at b8ec15b: 67 binaries, 1,125 passed, 0 failed, 1 ignored (the build's 1,117 plus my 8).
- `just perf-bench` at the defaults at b8ec15b: exit 0 against the baseline, every digest equal, 496 s. Recorded as `reports/perf/spec-112-verify.toml`.

**Peaks (AC10, from my sweep).**
- `developed_mix` and `developed_mix_scratch` against `stage-041-baseline.toml`: Q2 0.800 / 0.800 (374 MB), Q3 0.792 / 0.792 (457 MB), SL3 0.787 / 0.787 (445 MB), Pixel 7 Pro 0.788 / 0.788 (84 MB). All ≤ 0.84.
- M11 1.0000 / 1.0001 of `spec-111-verify.toml` (≤ 1.02).
- Every other row ≤ 1.0022 of `spec-111-verify.toml` (worst: Pixel `unpack`) (≤ 1.02).
- Sanity on the single sweep: Q3 `developed_mix` 0.643x baseline (≤ 0.70). Worst time row 1.047x `spec-111-verify` (M11 mono `develop`, 88 ms, no warp, untouched; the rounds put it at 0.988) (≤ 1.10).

**Time (AC11).** Five alternating rounds, `main` cdb8192 against the build head c686780 (`spec-112-verify-rounds.sh.txt` in the notes folder). Round 1 ran `main` first, round 2 the branch first, and so on. Each binary ran one `perf-bench` child per row (one warm-up, best of 5), 5 children per row per binary. The statistic is the median of per-child bests, branch over `main`, [ranges]. Load was 2.4 to 7.9 at the round starts, except a 24.4 spike at round 3's start from outside my jobs; none of my jobs ran. No `ERROR` or `MISMATCH`.
- GOOGLE-PIXEL-7-PRO `develop`: **0.829** (ceiling 0.9) [main 339-345 ms; branch 281-286 ms]
- GOOGLE-PIXEL-7-PRO `developed_mix`: **0.803** (ceiling 0.86) [main 554-560 ms; branch 446-448 ms]
- GOOGLE-PIXEL-7-PRO `developed_mix_scratch`: **0.806** (ceiling 0.86) [main 552-557 ms; branch 447-448 ms]
- LEICA-M11-PB `develop`: **0.988** (no ceiling: no warp, untouched) [main 84-89 ms; branch 85-89 ms]
- LEICA-M11-PB `developed_mix`: **0.982** (ceiling 1.01) [main 1087-1092 ms; branch 1071-1073 ms]
- LEICA-M11-PB `developed_mix_scratch`: **0.981** (ceiling 1.01) [main 1090-1091 ms; branch 1069-1071 ms]
- LEICA-M11-PB `mix_plane`: **1.002** (ceiling 1.04) [main 1005-1013 ms; branch 1008-1013 ms]
- LEICA-Q2 `develop`: **0.647** (ceiling 0.72) [main 683-727 ms; branch 441-456 ms]
- LEICA-Q2 `developed_mix`: **0.782** (ceiling 0.82) [main 2205-2286 ms; branch 1728-1740 ms]
- LEICA-Q2 `developed_mix_scratch`: **0.782** (ceiling 0.82) [main 2206-2283 ms; branch 1730-1740 ms]
- LEICA-Q2-MONO `develop`: **0.650** (ceiling 0.72) [main 681-705 ms; branch 439-454 ms]
- LEICA-Q3-PB `develop`: **0.648** (ceiling 0.72) [main 885-942 ms; branch 582-605 ms]
- LEICA-Q3-PB `developed_mix`: **0.777** (ceiling 0.82) [main 2801-2915 ms; branch 2190-2200 ms]
- LEICA-Q3-PB `developed_mix_scratch`: **0.780** (ceiling 0.82) [main 2805-2908 ms; branch 2195-2204 ms]
- LEICA-Q3-PB `mix_plane`: **0.977** (ceiling 1.04) [main 1815-1860 ms; branch 1772-1778 ms]
- LEICA-SL3-PB `develop`: **0.658** (ceiling 0.72) [main 862-912 ms; branch 563-579 ms]
- LEICA-SL3-PB `developed_mix`: **0.783** (ceiling 0.82) [main 2838-2933 ms; branch 2226-2240 ms]
- LEICA-SL3-PB `developed_mix_scratch`: **0.782** (ceiling 0.82) [main 2841-2877 ms; branch 2228-2241 ms]
- Every row is under its ceiling, so no re-run was needed. Every improved row's two ranges are disjoint. The untouched `mix_plane` rows are 0.977 and 1.002.

**Mutants.** Each ran in a scratch worktree copy of the verify head (my tests included), its own `target/`, tier A, `--no-fail-fast`, never in `src/`. 22 mutants: 20 red, 2 survived (v14 equivalent, v15 closed by V-2).
- v1 `hypot` to `sqrt` (in `RadialMap::new`): red (`hoisted_source_is_source_coord_bit_for_bit`, `_over_a_plane_grid`, V-3 extreme).
- v2 reciprocal `dy`: red (the same three).
- v3 the `m == 0` guard dropped: red (AC1 both, the grid, V-3).
- v4 the second tap row read from `y0`: red (AC1, colour and mix pins).
- v5 row stride `width + 1`: red (14 binaries).
- v6 the empty-plane check dropped (`kt` refused on 0 × 5): red (`tangential_terms_on_an_empty_plane_are_ok`).
- v7 framed row without `crop_origin_y`: red (AC3, V-1, mix pins).
- v8 framed column with `crop_origin_y`: red (AC3, V-1, mix pins).
- v9 step guards swapped: red **only** on V-1.
- v10 identity warp skips the gather: red **only** on V-1.
- v11 decode `w1 << 8`: red (AC5, V-3 both).
- v12 table never written: red (`the_mix_reads_its_columns_by_active_column`, V-3, the CA tile tests on `0xA5A5`).
- v13 decode slice three words (always computed; output-identical): red only on V-3 (the poisoned cell).
- v14 the mix lends `CaColumns::Computed` (output-identical): **survived**. It is an equivalent mutant for output; only time sees it (it is the per-pixel division the design measured at about 110 ms on the Q3). Not testable without timing.
- v15 CA band top halo `H − 1`: **survived** the build's tests; red on V-2 after the fix.
- v16 `C = 3·aw`: red (`scratch_len_after_the_fused_warp`, `ac5_scratch_len_is_the_formula`, `ac8_*`).
- v17 table words big-endian pairs: red (AC5, mix CA tests).
- v18 `radial_plan` skips the finite check: red (`framed_warp_refuses_as_the_warp_does`).
- v19 `cy` from `warp.cx` (in `RadialMap::new`): red (AC1 all, V-3).
- v20 framed walk rows by `step_x`: red (AC3, V-1, mix pins).
- v21 the plain band's end one row short: red (AC4, mix pins).
- v22 CA band bottom halo `H − 1`: red (AC4, V-2).
- Also: AC4's test with 512-row strips restored (`main`'s loop): red.

**Gates (AC12):** `just test` with the corpus (above), `lint-ci`, `lint`, `fmt-check`, `doc-check`, `lint-no-allow`, `wasm-check`, `semver-check`, `decisions-audit` (0 structural errors) all green at b8ec15b; `validate` and `cost-audit` after the sync. Fuzz at b8ec15b: `develop` 601 s, 19,399,572 runs, no crash; `demosaic` 601 s, 18,588,417 runs, no crash.

### Cost self-report

- **Tokens (total):** 22,580,131 (floor; see `notes`)
- **Estimated USD:** 15.38
- **Duration (minutes):** 110
- **Source of the number:** harness transcript, per `docs/cost-tracking.md` "Measuring a cycle"

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - The build branch is `feat/spec-112-developed-mix-cost`, not the `claude/spec-112-build-9edf26` the verify brief named; the verify branch and PR stack on the real one.
  - Two public doc lines reworded ("band scratch"); no code change.
- **Follow-up work identified:** none new. For the ship: the build's decode-form timing line for `DEC-095` item 4 stands; v14 shows that only time guards the table's use.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the spec. The brief named a build branch that does not exist; the build's notes gave the real one.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — A count test over bands needs both parities of `start − H`: `band_extent` rounds the top to even, so one parity hides an off-by-one. Worth a line in the band tests' docs whenever a halo is checked by count.

3. **If you did this task again, what would you do differently?**
   — Write the edge-case tests before running the mutants. I did, and two survivors (v9, v10) fell to them at once; the third (v15) needed a second pass that a parity sweep up front would have saved.
