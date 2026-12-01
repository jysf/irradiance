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
  id: HANDOFF-225
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-11-30
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 31277927           # REAL combined count — what cost-audit reads
  estimated_usd: 21.04             # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 108
  branch: feat/spec-112-developed-mix-cost
  pr: null
  completed_at: 2026-12-01         # YYYY-MM-DD
  notes: "A FLOOR measured over transcript ba9347e0-322d-4749-bdde-95293513e165.jsonl just before the handback commit (123 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 248 + cache-creation 286,065 (all 1-hour) + cache-read 30,882,022 + output 109,592, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is first-to-last transcript timestamp. The PR, CI watch and report that follow are not counted."   # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-01
---

# HANDOFF-225: Cut the developed mix's cost, output-identical

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-112` to `claude-opus-5` (acting as
implementer) for the **build** cycle. The developed mix with a warp evaluates its warp
through hoisted geometry straight into `dst` (no `A2`, no gather), mixes its rows in one
band, and reads the CA step's column geometry from its scratch (`DEC-095`); the mono
develop's `apply_warp_into` gets the same hoisting. Every output byte unchanged;
`scratch_len` with the mix becomes `A + T + R + C` with a warp and `T + R + C` without.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
  (its Design Notes are binding: output-identical is the gate)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-112-cut-the-developed-mix-s-cost-output-identical.md`
  ("Where the time goes", "The candidates, measured", the acceptance criteria, the failing
  tests, the rule-clause map, the mutants and the moved assertions are the contract)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The design probe** (outside the repo, notes folder
  `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/`):
  `spec-112-design-findings.md`; `spec-112-design-prototype.diff.txt` (against `main`
  `7ef6385`, switched by `IRR_FUSED`, `IRR_STRIP`, `IRR_ENC`, `IRR_WTAB`, `IRR_COLTAB`,
  `IRR_OLDWARP`, with `IRR_PROF` timers; not lint-clean, the column table a `Vec` standing
  in for the scratch); `spec-112-design-sweep.rs.txt` (the corpus sweep, an example file);
  `spec-112-design-rounds.sh.txt` and `spec-112-design-rounds-output.txt`.

### Decisions that apply

- `DEC-095` (proposed by this design) — the four changes and the new scratch. Accepted at
  ship, with amendment lines in `DEC-084` items 5 and 6, `DEC-088` item 4 and `DEC-094`
  item 4.
- `DEC-084` — the developed mix: the strips (item 5) and the scratch (item 6) this amends;
  the refusal order (item 7) it keeps.
- `DEC-088` — the CA step inside the mix (item 3) and its scratch (item 4).
- `DEC-094` — `T = w·(min(h, 4) + 8)`, independent of the strip height.
- `DEC-087` item 4 — the CA delay ring; `SPEC-110`'s column and row geometry.
- `DEC-060` §2 — `scratch_len` is exact; the scratch form allocates nothing.
- `DEC-043` — the crop scatter's affine map; `DEC-044` — bands tile.
- `DEC-091` — the measurement; AC10 is against named rows.
- `DEC-009` — the panic-free lints.

### Constraints that apply

- `no-panics-on-untrusted-input` — the hoisted warp, the framed write and the column table
  stay total for any geometry (zero rows or columns, a 1 × 1 plane, `m = 0`, a hostile
  halo).
- `oracle-must-be-shown-red` — each pre-registered mutant red, with the failing test named.
- `no-new-top-level-deps-without-decision`, `#![forbid(unsafe_code)]` — none. The column
  table is encoded with `to_bits` and `from_bits`, not a cast.

### Prior related work

- SPEC-093 (the developed mix, its strips and scratch) and SPEC-100 (the CA step in it).
- SPEC-110 (PRs 401 to 405) — `ChromaticShift::row` / `column`, the column table the
  sensor-geometry entries lend; the bilinear split.
- SPEC-111 (PRs 406 to 410) — `T` no longer depends on the strip height; its design's
  option D (drop the strips) is this spec's item 3.
- SPEC-107 — `just perf-bench` and the baseline.

### Facts the design probe measured (2026-11-30, this machine)

Mac16,8, M4 Pro, release, scratch worktrees of `main` `7ef6385`.

- **Profile on `main`:** Q3 `developed_mix` = strips 1,975 to 2,005 ms + warp 625 to 652 +
  gather 185 to 212; `mix_plane` 1,831 to 1,845. Q2, SL3, Pixel and M11 in the spec.
- **Each cut on the Q3:** hoisted warp 2,770 to 2,503 ms; then the framed write 2,344; one
  strip 2,332 (the Pixel 474 to 455); the column table in scratch 2,300 to 2,192; a warp
  column table 2,201 to 2,179 (not chosen). The mono `develop` 911 to 594 ms.
- **Full `perf-bench` of (a) to (d):** exit 0 against the baseline, every digest equal.
  `developed_mix` Q2 / Q3 / SL3 / Pixel at 0.64x / 0.64x / 0.64x / 0.81x of the baseline's
  time and 0.80x / 0.79x / 0.79x / 0.79x of its peak; M11 0.99x and 0.97x. The mono
  `develop` 0.64x to 0.71x on the warped bodies.
- **Corpus sweep, main against (a) to (d):** 16 DNGs, 1,984 lines a side, all identical
  (1,004 digests, 324 refusals, 656 `SCRATCHLEN` lines, which used `main`'s formula).
- **Five alternating rounds, prototype over `main`** (median of the per-child best of 5):
  `developed_mix` Q3 0.768, Q2 0.775, SL3 0.774, Pixel 0.811, M11 0.983 (scratch forms the
  same to 0.004); mono `develop` Q3 0.665, Q2 0.664, Q2 Monochrom 0.657, Pixel 0.842;
  untouched `mix_plane` Q3 1.005, M11 1.002. Load 3.0 to 6.1.

### Watch-outs found at design

- **The empty plane and `kt`.** Today `apply_warp_into` checks `kt` inside the pixel loop,
  so a 0-row or 0-column plane returns `Ok` whatever `kt` is. Hoisting the check must keep
  that (AC2).
- **`fx − cx` is computed twice in `source_coord`** (once into `dx`, once into `x'`); both
  give the same bits, so computing it once is the same value. Do not hoist a reciprocal of
  `m`, use FMA, or reorder `f` (mutants 2 and 3).
- **The framed write evaluates the warp over the whole `ActiveArea`'s geometry** (`width`,
  `height` and the optical centre of the `ActiveArea`, as today), only at the crop's
  pixels. Do not rebuild the map over the crop.
- **The column table is per `ActiveArea` column** (`ChromaticShift`'s width), not per plane
  column; `C = 4·aw`. The masked border passes through unresampled, as today.
- **One band with the CA step** develops `start − H .. end + H` clamped; the `CaDelay`
  keeps `start..end`. With `H` at the `ActiveArea` height that is the plane once.
- **`scratch_len` changes.** Move exactly the assertions the spec lists. If another numeric
  pin of the mix's scratch turns up, it is a missed move: list it in the handback.
- **AC11 is judged on alternating rounds, not one sweep.** At least five rounds, median of
  the per-child best. Use two scratch worktrees (`main` at the merge base, the build head),
  each with its own `target/`. Time only with none of your own jobs running, and record the
  load. One full `just perf-bench` sweep still runs for AC8 and AC10 and is committed as
  `reports/perf/spec-112.toml`.
- **Pins first, measure second.** Run the tier-B tests and the corpus sweep before the
  rounds.
- The full sweep takes about 9 minutes; the design's rounds (12 rows, five rounds, both
  binaries) about 25 minutes; the corpus sweep about 6 minutes a side.
- The `-PB` bodies have no licence. Commit only the TOML of scalars and digests.
- Commit-message bodies must be plain prose with no code tokens. The push ruleset rejects
  backticks, arrows and flags; reword rather than retry.

## Expected Deliverables

- The `src/warp.rs`, `src/develop.rs`, `src/color.rs` and `src/demosaic.rs` change
  implementing `DEC-095`, with the doc text the spec lists moved.
- The failing tests in the spec passing, the moved assertions moved, and each
  pre-registered mutant shown red by a temporary patch (or shown equivalent, with why), the
  failing test named in the handback.
- `reports/perf/spec-112.toml`: the full `just perf-bench` sweep at the defaults from a clean
  commit of the build branch, exiting 0 against the committed baseline. AC10's peaks from it.
- AC11's rounds: every row's median ratio and range, the round count, the load.
- The corpus sweep's line count and result, and the `SCRATCHLEN` lines that changed.
- One `CHANGELOG.md` `[Unreleased]` "Changed" entry (the spec gives its content).
- `just test` (with the corpus), `just lint-ci`, `just fmt-check`, `just doc-check`,
  `just lint-no-allow`, `just wasm-check`, `just validate`, `just cost-audit` and
  `just decisions-audit` green; the `develop` and `demosaic` fuzz targets for at least 10
  minutes each. A PR against `main` from `feat/spec-112-developed-mix-cost`, referencing
  HANDOFF-225, SPEC-112, STAGE-041, PROJ-006 and DEC-095.

## Out of Scope

- A threaded developed mix (new public API; a candidate line only if onyx asks).
- Fusing the mono develop's warp and gather (its released `scratch_len`).
- Hoisting the colour warp (`warp_sample3`); the warp's own column table unless within AC11.
- The CA arithmetic, `H`, `ca_ring_len`, the mix kernel, the band traversal.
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

- **Branch / PR:** `feat/spec-112-developed-mix-cost` (PR linked in the PR body; opened after this handback)
- **Completed at:** 2026-12-01
- **All acceptance criteria met?** Yes. AC4's test asserts the band's normaliser calls per raw row equal one band traversal's, not `w ×` rows (see Deviations).

**What changed.** `src/warp.rs`: `RadialMap` (`new` / `row` / `source` / `sample`) and `radial_plan` (finite check, identity, empty plane, then the `kt` refusal); `apply_warp_into` runs on it; `bilinear_sample` and `ChromaticShift::resample` are now test-only oracles; the CA column table (`CA_COLUMN_WORDS`, `write_column_words`, `column_from_words`, `resample_column`). `src/develop.rs`: `warp_framed_into` (the warp at each crop pixel straight into its oriented `dst` slot through the `CropScatter`-style affine walk), `mix_strip_and_ring` / `mix_needed_scratch` / `strips_and_ring` with `C`, the docs. `src/color.rs`: one band in `mix_strips_with` and `mix_strips_shifted`, `MixCa`, `CaDelay`'s `CaColumns` (`Computed` / `Table` / `Words`) through a `CaColumnSource` generic. `src/demosaic.rs`: `MIX_STRIP_ROWS` gone; `BAND_HALO` is `pub(crate)` for AC4's test.

**Recorded on `main` first** (scratch worktree of `cdb8192`): `just test` with the corpus, 1,108 passed / 0 failed. AC4's count on `main`: 51,700 normaliser calls without the CA step and 63,200 with it (H = 63) on the 8 × 1,100 plane, against 8,800 for one pass over the band, so it fails on `main` as designed. AC1/AC3/AC5 cannot compile on `main`; AC6's literals fail on `main`'s formula; AC2 passes on `main` (it pins the order).

**AC7 / bit identity.** Every pin passes unchanged: `just test` with the corpus, 1,117 passed / 0 failed / 1 ignored (`main` 1,108; nine new tests), including SPEC-093's and SPEC-100's developed-mix pins and their `warp_alpha` and Framing variants, the mono develop's and every colour, plane and threaded pin. `DEVELOP_VERSION` "8", `MONO_MIX_VERSION` "1".

**AC8, corpus sweep** (the design's binary, main `cdb8192` against `0d9106f`, which has the same output code as the head; 16 DNGs): 1,984 lines a side; every one of 1,004 digests and 324 refusal lines identical. 132 of 656 `SCRATCHLEN` lines differ, all mix lines: 120 shrink with an applied warp (Pixel 3a and 7 Pro 24 each, the three Q2 Monochroms 12 each, Q2 / Q3 / SL3 12 each) and 12 grow at `warp_alpha` 0 (Q2 / Q3 / SL3, 4 each, by `C`). Q3 120,992,768 to 60,877,824 and 343,296 to 381,440 at alpha 0; Q2 94,527,488 to 47,600,576 and 303,264 to 336,832; Pixel 7 Pro 22,701,936 to 11,397,552 (46,584 unchanged); M11 114,432 unchanged.

**AC10, peaks** (`reports/perf/spec-112.toml`, full sweep from clean commit `425c016`, exit 0 against the baseline, 524 s): `developed_mix` / `_scratch` peak vs baseline Q2 0.800 / 0.800, Q3 0.792 / 0.792 (457.2 MB), SL3 0.787 / 0.787, Pixel 0.788 / 0.788 (all ≤ 0.84); M11 1.000 / 1.000 of `spec-111-verify` (≤ 1.02); worst other row 1.0026 (Pixel `unpack`) (≤ 1.02).

**AC11, time.** Sanity on the single sweep: Q3 `developed_mix` 0.658x of baseline (≤ 0.70); worst row 1.083x of `spec-111-verify` (M11 `colour_f32_threaded`, untouched) (≤ 1.10). Five alternating rounds (main `cdb8192` and `425c016`, scratch worktrees with their own `target/`, median of per-child best, branch over main; load 3.5 to 5.5, none of my jobs running):
- `developed_mix`: Q3 0.772 [main 2,849 to 2,927, branch 2,210 to 2,256, 10 children], Q2 0.775, SL3 0.780, Pixel 0.802, M11 0.978 (ceilings 0.82 / 0.82 / 0.82 / 0.86 / 1.01).
- `developed_mix_scratch`: Q3 0.770, Q2 0.762, SL3 0.774, Pixel 0.804, M11 0.982.
- Mono `develop`: Q3 0.658, Q2 0.651, SL3 0.661, Q2 Monochrom 0.652 (≤ 0.72), Pixel 0.830 (≤ 0.90).
- `mix_plane`: Q3 0.974, M11 0.995 (≤ 1.04).
Every improved row's two ranges are disjoint; 5 children per row per binary (10 for the Q3 mix rows, matched twice by substring).

**A timing finding.** The first sweep (commit `3825b72`) had the Leica mix at 0.73x of baseline (Q3 2,489 ms). A pass profile showed the band at 2,133 ms, slower than computing the column per pixel (2,001) or lending a `Vec` (1,943): the words were decoded through a byte array, which kept the compiler from folding them into one load. Reading the exact four words and combining them by shifts (`425c016`) gives 1,837 ms, the prototype's. Output unchanged (AC5, the developed-mix and Leica tier-B pins rerun).

**Mutants** (each a temporary patch in a scratch worktree, reverted by checkout; failing tests named):
1. `hypot` to `sqrt`: `hoisted_source_is_source_coord_bit_for_bit` and `hoisted_source_is_source_coord_over_a_plane_grid` (the source bits differ; the sampled values happen to agree, so `apply_warp_into_equals_the_per_pixel_oracle` passes). On macOS the 13 × 9 plane at `cx = 0.37` separates them, but PR CI on Linux showed glibc's `hypot` equal to the plain square root on every AC1 fixture, so the mutant would have survived there. The build added the grid fixture (every plane up to 48 × 48 at AC1's six centres, three pixels each); `the_fixtures_separate_hypot_from_sqrt` asserts some grid plane separates them on the running platform (290 on macOS; at least one on Linux, where CI now passes).
2. reciprocal `dy`: `hoisted_source_is_source_coord_bit_for_bit`.
3. Horner `f`: `hoisted_source_is_source_coord_bit_for_bit`.
4. x/y swapped for 5 to 8: `framed_warp_equals_the_warp_then_the_gather`, `ac1_parity_grid_composes_every_option`, `ac1_the_developed_mix_is_the_mono_develop_of_the_mixed_plane`, `ac4_ca_strips_tile_with_an_offset_frame_and_orientation_8`.
5. no `crop_origin`: the same four.
6. 512-row strips kept: `the_mix_develops_its_rows_in_one_band`.
7. high word first: `the_mix_column_table_is_the_column`, `the_mix_reads_its_columns_by_active_column`, both `ac4_ca_strips_*`.
8. plane column: `the_mix_reads_its_columns_by_active_column` (new left-offset fixture), `ac4_the_mix_is_the_mono_develop_of_the_ca_plane`; `ac4_ca_strips_tile_with_an_offset_frame_and_orientation_8` cannot separate it (left edge 0), as the spec expected.
9. `A + max(A, T + R)`: `scratch_len_after_the_fused_warp`, `ac9_scratch_len_under_the_mix_is_the_strip_formula`, `ac5_scratch_len_is_the_formula`.
10. `C` by plane width: `ac5_scratch_len_is_the_formula` (22-wide plane, 20-wide area), `ac8_the_sizing_entries_check_only_what_they_need`; `scratch_len_after_the_fused_warp` passes (its grid has no masked border).

**AC12, gates:** `just test` with the corpus (above), `lint-ci`, `lint`, `fmt-check`, `doc-check`, `lint-no-allow`, `wasm-check`, `semver-check` green; `validate`, `cost-audit`, `decisions-audit` after the sync (PR body); `develop` and `demosaic` fuzz targets 600 s each (PR body).

### Cost self-report

- **Tokens (total):** 31,277,927 (floor; see `notes`)
- **Estimated USD:** 21.04
- **Duration (minutes):** 108
- **Source of the number:** harness transcript, per `docs/cost-tracking.md` "Measuring a cycle"

### Drift and new artifacts

- **New decisions emitted:** none (`DEC-095` built as written).
- **Deviations from spec:**
  - AC4's test: the band kernel calls the normaliser several times per raw sample (its neighbours), so "the count is `w ×` the band's rows" cannot hold on `main` or the branch. The test asserts the per-row call counts equal one `develop_rows_banded_in` pass over the band's rows and that exactly the band's extent is read. It fails on `main` (51,700 calls against 8,800).
  - A missed move: `tests/developed_mix.rs` `HELD` pinned the warped Pixels' mix `scratch_len` at `2A` (3a 24,385,536; 7 Pro 22,701,936) and that it equals the mono develop's. Moved to `A + T` (12,241,152; 11,397,552) and `mono / 2 + T`.
  - AC1's fixtures did not separate `hypot` from `sqrt` on Linux (found by PR CI); added the 48 × 48 plane grid (`hoisted_source_is_source_coord_over_a_plane_grid`).
  - Added `the_mix_reads_its_columns_by_active_column` (left-offset `ActiveArea`, mutant 8) and `framed_warp_refuses_as_the_warp_does` and `the_fixtures_separate_hypot_from_sqrt`.
  - `tests/support/developed_mix.rs` `developed` now fills the scratch with `0xA5A5` (was `0x5A5A`), as AC5 names.
  - `bilinear_sample` and `ChromaticShift::resample` are `#[cfg(test)]` (no non-test caller left); `BAND_HALO` is `pub(crate)`.
- **Follow-up work identified:** none new; the design's candidates stand (threaded developed mix if onyx asks; the mono develop's fused warp and gather; hoisting `warp_sample3`).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — AC4's count assumed one normaliser call per raw sample; it took a run to see the kernel reads neighbours. The moved-assertions list missed the tier-B `HELD` table.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That the column table's decode form matters for codegen: a byte-array decode is exact but about 130 ms slower on the Q3 than the division it replaces. Worth a line in `DEC-095` item 4 at ship.

3. **If you did this task again, what would you do differently?**
   — Profile the passes against the prototype before the first full sweep, not after it; it would have saved one 9-minute sweep.
